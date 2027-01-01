//! ブラウザの入口（wasm の時だけ）。JavaScript（`boot.js`）が [`WebHandle`] を作り、canvas を渡して起こす。
//!
//! 画面（[`App`]）を canvas に出す。ここは薄い層:
//! - ブラウザの言葉（`navigator.language`）と、開いた URL の path と引数（`location.pathname`・`location.search`）を渡す。
//!   戻る・進む（`popstate`）でも渡し直す。
//! - 画面の頼み（[`Effect`]）を行う: 同じ源の server の `/api/…` を読む（ブラウザの fetch。CSP の `connect-src 'self'`）・
//!   URL を替えて履歴に積む（使う人が選んだ時）か、今の履歴を替える（画面が自ら直した時）・別の page（Issue link table）を
//!   この tab で開く。
//! - 画面の今の状態を、`document.body` の `data-` の欄に書く（`data-state`・`data-lang`・`data-view`・`data-board`・
//!   `data-issues`・`data-raised`・`data-issue`・`data-order`・`data-bars`。canvas は DOM を持たないので、ブラウザの試験が読む）。
//! - 起こしたら canvas に focus を置く（egui は canvas の key だけを聞く）。
//! - 描くのは WebGL2 だけ（[`options`]）。Issue links の光る物の描き手（`chart::gpu`）を、起こす時に置く。
use std::cell::Cell;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

use crate::i18n::Lang;
use crate::{App, Effect, Failure, Fetch, Status, chart, theme};

/// JavaScript から起こす取っ手。
#[wasm_bindgen]
pub struct WebHandle {
    runner: eframe::WebRunner,
}

#[wasm_bindgen]
impl WebHandle {
    #[wasm_bindgen(constructor)]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        // 誤りを、ブラウザの console に出す（2 度目の初めは、何もしない）。
        eframe::WebLogger::init(log::LevelFilter::Info).ok();
        Self {
            runner: eframe::WebRunner::new(),
        }
    }

    /// canvas に画面を出す。
    #[wasm_bindgen]
    pub async fn start(&self, canvas: web_sys::HtmlCanvasElement) -> Result<(), JsValue> {
        let window = web_sys::window().ok_or("no window")?;
        let lang = Lang::from_browser(&window.navigator().language().unwrap_or_default());
        let focused = canvas.clone();
        self.runner
            .start(
                canvas,
                options(),
                Box::new(move |cc| {
                    theme::apply(&cc.egui_ctx);
                    match &cc.wgpu_render_state {
                        Some(state) => chart::gpu::install(state),
                        None => log::error!("wgpu で描けないので、Issue links の光る物を描けない"),
                    }
                    Ok(Box::new(Shell::new(&cc.egui_ctx, lang)))
                }),
            )
            .await?;
        if let Err(error) = focused.focus() {
            log::warn!("canvas に focus を置けない: {error:?}");
        }
        Ok(())
    }
}

/// canvas に描く設定。案 1・2 は WebGL2 で描く。WebGPU は使わない（wgpu の既定は、WebGPU が在ればそちらを選ぶ。
/// ブラウザごとに描き方が分かれないように、wgpu の GL（WebGL2）だけを許す。Cargo.toml も webgpu の feature を入れない）。
fn options() -> eframe::WebOptions {
    let mut setup = eframe::egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    setup.instance_descriptor.backends = eframe::wgpu::Backends::GL;
    eframe::WebOptions {
        wgpu_options: eframe::WgpuConfiguration {
            wgpu_setup: setup.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// 読みの答え（頼みの番号と、答え）。
type Answer = (u64, Result<Vec<u8>, Failure>);

/// 画面と、ブラウザとのつなぎ。
struct Shell {
    app: App,
    /// 読みの答えを、描く糸に渡す。
    answers: (Sender<Answer>, Receiver<Answer>),
    /// 戻る・進むで、URL が替わった。
    popped: Rc<Cell<bool>>,
    /// `popstate` の聞き手（落とすと外れるので、持っておく）。
    _popstate: Closure<dyn FnMut()>,
    /// `data-` の欄に書いてある状態。
    written: Option<Status>,
}

impl Shell {
    fn new(ctx: &egui::Context, lang: Lang) -> Self {
        let popped = Rc::new(Cell::new(false));
        let popstate = Closure::new({
            let (popped, ctx) = (popped.clone(), ctx.clone());
            move || {
                popped.set(true);
                ctx.request_repaint();
            }
        });
        if let Some(window) = web_sys::window() {
            let listener = popstate.as_ref().unchecked_ref();
            if let Err(error) = window.add_event_listener_with_callback("popstate", listener) {
                log::error!("戻る・進むを聞けない: {error:?}");
            }
        }
        Self {
            app: App::new(lang, &path(), &search()),
            answers: channel(),
            popped,
            _popstate: popstate,
            written: None,
        }
    }

    fn perform(&self, effect: Effect, ctx: &egui::Context) {
        match effect {
            Effect::Fetch(Fetch { id, url }) => {
                let (answers, ctx) = (self.answers.0.clone(), ctx.clone());
                wasm_bindgen_futures::spawn_local(async move {
                    let answer = fetch(&url).await;
                    // 画面が無くなった後の答えは、捨てる。
                    answers.send((id, answer)).ok();
                    ctx.request_repaint();
                });
            }
            Effect::Push(url) => {
                if let Err(error) =
                    history(|history| history.push_state_with_url(&JsValue::NULL, "", Some(&url)))
                {
                    log::error!("履歴に積めない: {error:?}");
                }
            }
            Effect::Replace(url) => {
                if let Err(error) = history(|history| {
                    history.replace_state_with_url(&JsValue::NULL, "", Some(&url))
                }) {
                    log::error!("今の履歴を替えられない: {error:?}");
                }
            }
            Effect::Open(url) => {
                let opened = web_sys::window()
                    .ok_or_else(|| JsValue::from_str("no window"))
                    .and_then(|window| window.location().assign(&url));
                if let Err(error) = opened {
                    log::error!("{url} を開けない: {error:?}");
                }
            }
        }
    }
}

/// ブラウザの履歴に `change` を行う。
fn history(change: impl FnOnce(&web_sys::History) -> Result<(), JsValue>) -> Result<(), JsValue> {
    let history = web_sys::window()
        .ok_or_else(|| JsValue::from_str("no window"))?
        .history()?;
    change(&history)
}

/// 同じ源の `url` を、ブラウザの fetch で読む。
async fn fetch(url: &str) -> Result<Vec<u8>, Failure> {
    let unreachable = |error: JsValue| {
        log::warn!("{url} が答えない: {error:?}");
        Failure::Unreachable
    };
    let window = web_sys::window().ok_or(Failure::Unreachable)?;
    let response: web_sys::Response = JsFuture::from(window.fetch_with_str(url))
        .await
        .map_err(unreachable)?
        .dyn_into()
        .map_err(unreachable)?;
    let body = JsFuture::from(response.array_buffer().map_err(unreachable)?)
        .await
        .map_err(unreachable)?;
    let bytes = js_sys::Uint8Array::new(&body).to_vec();
    if response.ok() {
        Ok(bytes)
    } else {
        Err(Failure::Answered {
            status: response.status(),
            body: bytes,
        })
    }
}

impl eframe::App for Shell {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        while let Ok((id, answer)) = self.answers.1.try_recv() {
            self.app.answered(id, answer);
        }
        if self.popped.take() {
            self.app.moved(&path(), &search());
        }
        self.app.ui(ui);
        let ctx = ui.ctx().clone();
        for effect in self.app.take_effects() {
            self.perform(effect, &ctx);
        }
        let status = self.app.status();
        if self.written.as_ref() != Some(&status) {
            write(&status);
            self.written = Some(status);
        }
    }
}

/// 今の URL の path（`/`・`/order`）。
fn path() -> String {
    web_sys::window()
        .and_then(|window| window.location().pathname().ok())
        .unwrap_or_default()
}

/// 今の URL の引数（`?…`）。
fn search() -> String {
    web_sys::window()
        .and_then(|window| window.location().search().ok())
        .unwrap_or_default()
}

/// 今の状態を、`document.body` の `data-` の欄に書く。
fn write(status: &Status) {
    let Some(body) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.body())
    else {
        return;
    };
    let data = body.dataset();
    for (name, value) in [
        ("state", status.state),
        ("lang", status.lang),
        ("view", status.view),
        ("board", status.board),
        ("issues", status.issues.as_str()),
        ("raised", status.raised.as_str()),
        ("issue", status.issue.as_str()),
        ("order", status.order.as_str()),
        ("bars", status.bars.as_str()),
    ] {
        if let Err(error) = data.set(name, value) {
            log::warn!("data-{name} を書けない: {error:?}");
        }
    }
}
