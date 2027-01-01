//! ブラウザの入口（wasm の時だけ）。JavaScript（`weave-boot.js`）が [`start`] を呼ぶ。
//!
//! ここは薄い層:
//! - ブラウザの言葉（`navigator.language`）と URL の引数（`location.search`）を、状態（[`Weave`]）に渡す。戻る・進む（`popstate`）でも。
//! - `/api/board` を、開いた時と 60 秒ごとに、同じ源の fetch で読む（CSP の `connect-src 'self'`）。
//! - 使う人のした事（糸の名・結び目・右の板の結びを押す・済みも出す・絞り・選びを外す）を `document` で 1 度だけ聞き、状態に渡す。
//!   URL が替われば、履歴に積む（`pushState`）か、今の履歴を替える（`replaceState`）。
//! - 描き直す: HTML の字（`page.rs`）と、canvas の糸と結び目（`gl.rs`。待ちの糸が在る間だけ、`requestAnimationFrame` で明滅させる）。
//! - 今の状態を、`document.body` の `data-` の欄に書く（`data-state`・`data-lang`・`data-view`・`data-board`・`data-issues`・
//!   `data-raised`・`data-issue`・`data-rows`・`data-columns`・`data-knots`・`data-arcs`。ブラウザの試験が読む）。
//!
//! 聞き手（Closure）は、page の続く間ずっと要るので、`forget` で持ち続ける。
use std::cell::RefCell;
use std::rc::Rc;

use local_issues_view_core::board::API;
use local_issues_view_core::query::Only;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Element, Event, HtmlCanvasElement, HtmlInputElement, KeyboardEvent, MouseEvent};

use crate::gl::Painter;
use crate::loom::{Hit, Loom};
use crate::page::Page;
use crate::paint::paint;
use crate::state::{Act, Failure, Nav, REFRESH_MS, Weave};
use crate::words::Lang;

/// 画面とブラウザのつなぎ。
struct Shell {
    weave: Weave,
    page: Page,
    painter: Painter,
    /// 今の並び（読めるまでは無い）。
    loom: Option<Loom>,
    /// 待ちの糸が在り、明滅させている。
    animating: bool,
    /// 明滅の frame を頼んである。
    frame: bool,
    /// frame ごとに呼ぶ関数（`requestAnimationFrame` に渡す。起こす時に 1 度作る）。
    on_frame: Option<js_sys::Function>,
}

type Shared = Rc<RefCell<Shell>>;

/// Issue link table を起こす。
#[wasm_bindgen]
pub fn start() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let doc = window.document().ok_or("no document")?;
    let lang = Lang::from_browser(&window.navigator().language().unwrap_or_default());
    let canvas: HtmlCanvasElement = doc
        .get_element_by_id("screen")
        .ok_or("#screen が無い")?
        .dyn_into()?;
    let shell = Rc::new(RefCell::new(Shell {
        weave: Weave::new(lang, &search()),
        page: Page::find(doc.clone())?,
        painter: Painter::new(canvas.clone())?,
        loom: None,
        animating: false,
        frame: false,
        on_frame: None,
    }));
    // 待ちの糸が在る間、frame ごとに描き直す（明滅）。無くなったら、次の frame を頼まない。
    let on_frame = Closure::<dyn FnMut(f64)>::new({
        let shell = shell.clone();
        move |millis: f64| {
            let mut shell = shell.borrow_mut();
            if shell.animating {
                shell.painter.draw(millis / 1000.0);
                request(shell.on_frame.as_ref());
            } else {
                shell.frame = false;
            }
        }
    });
    shell.borrow_mut().on_frame = Some(
        on_frame
            .as_ref()
            .unchecked_ref::<js_sys::Function>()
            .clone(),
    );
    on_frame.forget();
    render(&shell);
    reload(&shell);

    // 60 秒ごとに読み直す。
    let tick = Closure::<dyn FnMut()>::new({
        let shell = shell.clone();
        move || reload(&shell)
    });
    window.set_interval_with_callback_and_timeout_and_arguments_0(
        tick.as_ref().unchecked_ref(),
        REFRESH_MS,
    )?;
    tick.forget();

    // 戻る・進む。
    let popstate = Closure::<dyn FnMut()>::new({
        let shell = shell.clone();
        move || {
            let nav = shell.borrow_mut().weave.moved(&search());
            follow(nav);
            render(&shell);
        }
    });
    window.add_event_listener_with_callback("popstate", popstate.as_ref().unchecked_ref())?;
    popstate.forget();

    // 押した物（HTML の字）。
    let click = Closure::<dyn FnMut(MouseEvent)>::new({
        let shell = shell.clone();
        move |event: MouseEvent| clicked(&shell, &event)
    });
    doc.add_event_listener_with_callback("click", click.as_ref().unchecked_ref())?;
    click.forget();

    // 糸の名を、Enter か空白の key でも選べる。
    let key = Closure::<dyn FnMut(KeyboardEvent)>::new({
        let shell = shell.clone();
        move |event: KeyboardEvent| {
            // 新しいタブで開く link（糸の名の中の対の札）は、ブラウザに任せる。
            let pressed = event.key() == "Enter" || event.key() == " ";
            if !pressed || closest(&event, NEW_TAB).is_some() {
                return;
            }
            if let Some(key) =
                closest(&event, "li[data-pick]").and_then(|e| e.get_attribute("data-pick"))
            {
                event.prevent_default();
                act(&shell, Act::Pick(key));
            }
        }
    });
    doc.add_event_listener_with_callback("keydown", key.as_ref().unchecked_ref())?;
    key.forget();

    // 済みも出す。
    let change = Closure::<dyn FnMut(Event)>::new({
        let shell = shell.clone();
        move |event: Event| {
            let input = event
                .target()
                .and_then(|target| target.dyn_into::<HtmlInputElement>().ok())
                .filter(|input| input.id() == "done");
            if let Some(input) = input {
                act(&shell, Act::Done(input.checked()));
            }
        }
    });
    doc.add_event_listener_with_callback("change", change.as_ref().unchecked_ref())?;
    change.forget();

    // 糸と結び目（canvas）。
    let pressed = Closure::<dyn FnMut(MouseEvent)>::new({
        let shell = shell.clone();
        move |event: MouseEvent| {
            let hit = {
                let shell = shell.borrow();
                let Some(loom) = &shell.loom else { return };
                match loom.hit(event.offset_x() as f32, event.offset_y() as f32) {
                    Hit::Row(row) => shell
                        .weave
                        .board()
                        .map(|board| Act::Pick(board.issues[loom.rows[row].issue].key.clone())),
                    Hit::Ground => Some(Act::Clear),
                }
            };
            if let Some(hit) = hit {
                act(&shell, hit);
            }
        }
    });
    canvas.add_event_listener_with_callback("click", pressed.as_ref().unchecked_ref())?;
    pressed.forget();

    if let Some(body) = doc.body() {
        body.dataset().set("state", "ready")?;
    }
    Ok(())
}

/// 新しいタブで開く link。
const NEW_TAB: &str = "a[target=_blank]";

/// `event` の的から近い、`selector` に合う要素。
fn closest(event: &Event, selector: &str) -> Option<Element> {
    event
        .target()?
        .dyn_into::<Element>()
        .ok()?
        .closest(selector)
        .ok()
        .flatten()
}

/// HTML の字を押した。
fn clicked(shell: &Shared, event: &MouseEvent) {
    // 字を選ぼうと引いた後の click は、選びに使わない（字を写せるように）。
    let selecting = web_sys::window()
        .and_then(|window| window.get_selection().ok().flatten())
        .is_some_and(|selection| !selection.is_collapsed());
    // 新しいタブで開く link（糸の名の中の対の札・外の課題）は、ブラウザに任せる（課題は選ばない）。
    if closest(event, NEW_TAB).is_some() {
        return;
    }
    if let Some(pick) = closest(event, "[data-pick]") {
        // 新しいタブで開く押し方（Ctrl・Cmd・Shift・中の釦）は、ブラウザに任せる。
        let other_tab =
            event.ctrl_key() || event.meta_key() || event.shift_key() || event.button() != 0;
        if other_tab || selecting {
            return;
        }
        event.prevent_default();
        if let Some(key) = pick.get_attribute("data-pick") {
            act(shell, Act::Pick(key));
        }
    } else if let Some(button) = closest(event, "[data-only]") {
        let id = button.get_attribute("data-only").unwrap_or_default();
        let only = Only::ALL
            .into_iter()
            .find(|only| only.id().unwrap_or("all") == id)
            .unwrap_or_default();
        act(shell, Act::Only(only));
    } else if closest(event, "[data-act=clear]").is_some() {
        act(shell, Act::Clear);
    }
}

/// 使う人のした事を状態に渡し、URL が替われば履歴に積んで描き直す。
fn act(shell: &Shared, act: Act) {
    let nav = shell.borrow_mut().weave.act(act);
    if nav.is_some() {
        follow(nav);
        render(shell);
    }
}

/// URL を替える。
fn follow(nav: Option<Nav>) {
    let Some(nav) = nav else { return };
    let Some(history) = web_sys::window().and_then(|window| window.history().ok()) else {
        return;
    };
    let done = match &nav {
        Nav::Push(url) => history.push_state_with_url(&JsValue::NULL, "", Some(url)),
        Nav::Replace(url) => history.replace_state_with_url(&JsValue::NULL, "", Some(url)),
    };
    if let Err(error) = done {
        web_sys::console::error_2(&JsValue::from_str("URL を替えられない"), &error);
    }
}

/// 読む（読み直す）。前の頼みの答えがまだ無くても頼み直し、遅れて届いた答えは捨てる。
fn reload(shell: &Shared) {
    let id = shell.borrow_mut().weave.fetch();
    write(&shell.borrow());
    let shell = shell.clone();
    wasm_bindgen_futures::spawn_local(async move {
        let answer = fetch(API).await;
        let (changed, nav) = shell.borrow_mut().weave.answered(id, answer);
        follow(nav);
        if changed {
            render(&shell);
        } else {
            write(&shell.borrow());
        }
    });
}

/// 同じ源の `url` を、ブラウザの fetch で読む。
async fn fetch(url: &str) -> Result<Vec<u8>, Failure> {
    let unreachable = |error: JsValue| {
        web_sys::console::warn_2(&JsValue::from_str(&format!("{url} が答えない")), &error);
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

/// みな描き直す（HTML の字・canvas・`data-` の欄）。
fn render(shared: &Shared) {
    let mut shell = shared.borrow_mut();
    let shell = &mut *shell;
    shell.loom = shell.weave.loom();
    if let Err(error) = shell.page.render(&shell.weave, shell.loom.as_ref()) {
        web_sys::console::error_2(&JsValue::from_str("字を置けない"), &error);
    }
    let ratio = web_sys::window().map_or(1.0, |window| window.device_pixel_ratio());
    match (&shell.loom, shell.weave.board()) {
        (Some(loom), Some(board)) => {
            let selected = shell.weave.query.issue.as_deref().and_then(|key| {
                loom.rows
                    .iter()
                    .position(|row| board.issues[row.issue].key == key)
            });
            let floats = paint(board, loom, selected);
            shell.painter.load(&floats, loom.width, loom.height, ratio);
            shell.animating = loom.rows.iter().any(|row| row.waiting);
        }
        _ => {
            shell.painter.load(&[], 1.0, 1.0, ratio);
            shell.animating = false;
        }
    }
    shell.painter.draw(now());
    write(shell);
    if shell.animating && !shell.frame {
        shell.frame = true;
        request(shell.on_frame.as_ref());
    }
}

/// 次の frame で `callback` を呼ぶ。
fn request(callback: Option<&js_sys::Function>) {
    let (Some(window), Some(callback)) = (web_sys::window(), callback) else {
        return;
    };
    if let Err(error) = window.request_animation_frame(callback) {
        web_sys::console::error_2(&JsValue::from_str("frame を頼めない"), &error);
    }
}

/// 今の時刻（秒。明滅に使う）。
fn now() -> f64 {
    js_sys::Date::now() / 1000.0
}

/// 今の URL の引数（`?…`）。
fn search() -> String {
    web_sys::window()
        .and_then(|window| window.location().search().ok())
        .unwrap_or_default()
}

/// 今の状態を、`document.body` の `data-` の欄に書く。
fn write(shell: &Shell) {
    let Some(body) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.body())
    else {
        return;
    };
    let status = shell.weave.status();
    let data = body.dataset();
    for (name, value) in [
        ("lang", status.lang),
        ("view", "weave"),
        ("board", status.board),
        ("issues", status.issues.as_str()),
        ("raised", status.raised.as_str()),
        ("issue", status.issue.as_str()),
        ("rows", status.rows.as_str()),
        ("columns", status.columns.as_str()),
        ("knots", status.knots.as_str()),
        ("arcs", status.arcs.as_str()),
    ] {
        if let Err(error) = data.set(name, value) {
            web_sys::console::warn_2(
                &JsValue::from_str(&format!("data-{name} を書けない")),
                &error,
            );
        }
    }
}
