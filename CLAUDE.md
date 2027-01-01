# local-issues-view

HUMAN と AI だけが使うローカルの課題管理（local-issues）の課題と結びを見せる画面。データは local-issues の API から読むだけ（local-issues は別の Rust の server。Smithy の restJson1 で、読むのは GET だけ。手元では `http://127.0.0.1:8811`、container からは `http://local-issues.box:8080`）。課題は AI-121。作りは token-usage-view（four-keys-view から作った物）を雛形に写した。

## 作り

- `crates/server`: 画面を配る server（package `local-issues-view`・binary `local-issues-view-server`）。アクセス制御（断る答えの形は `src/errors.rs`）・`/healthz`・画面の file・`/licenses/`・画面が読む道 `/api/board`（`src/board.rs`。local-issues を呼ぶ所は `src/upstream.rs`・`src/upstream/local_issues.rs`）。data も鍵も token も持たない。
- `crates/core`: server と 2 つの画面が使う物（名とバージョン・訳の鍵と値・`/api/board` の答えの型とそれを組む計算 `src/board.rs`・URL の引数 `src/query.rs`）。HTTP・時計・file に触れない。wasm でも build する。
- `crates/app`: 画面（egui を WebAssembly にして server が配る）。暗い地だけ。描くのは wgpu の WebGL2 だけ（`src/web.rs`。WebGPU は使わない）。字は `locales/{ja,en}/main.ftl`。
- `crates/weave`: Issue link table（`/weave`。egui を使わない 2 つ目の wasm。wasm-bindgen と web-sys で WebGL2 を直に使い、shader は GLSL ES 3.00）。字は canvas の上の HTML（`src/page.rs`）で、訳は `src/words.rs` の小さな表（egui の画面の訳の file と同じ鍵は同じ字）。並べる計算と状態は native で試験する。
- `crates/local-issues-client`: local-issues を呼ぶ側の crate（`model/local-issues/` の定義から `ci/gen.sh` が作った物。手で直さない。バージョンは `ci/upstream.env`）。default-members の外なので、試験は `cargo test -p local_issues_client`。
- `e2e/stub.mjs`: 偽の local-issues（作り物の課題 16 個。対と子も持つ）。ブラウザの試験と、公開する写しを撮る時に使う。
- 設定は `LOCAL_ISSUES_VIEW_LISTEN`（既定 `127.0.0.1:8823`）と `LOCAL_ISSUES_VIEW_UPSTREAM_URL`（local-issues の API の聞く先。既定 `http://127.0.0.1:8811`）。

## 3 つの見方と段

- 見方: Issue links（`/`）・Start order（`/order`）・Issue link table（`/weave`）。上の帯に 3 つの名を並べ、押すと URL の引数をそのままに移る（Issue link table との間は、別の wasm なので page ごと開く）。
- 段: 骨 → 定義と API（呼ぶ側の crate・`model/`・`ci/gen.sh`・`/api/board`・e2e の作り物の相手）→ 案 1 Issue links（済み。v0.1.0。`crates/app/src/chart/`・右の板 `src/detail.rs`）→ 起こして lightboard の上の帯から link → 案 2 Start order（済み。v0.2.0。`crates/app/src/order.rs`）→ 案 3 Issue link table（済み。v0.3.0。別の wasm の crate `crates/weave`）→ 対の課題と子の課題（済み。v0.4.0。local-issues 0.3.0 の対・親の欄を 3 つの見方と右の板に出す）→ 見方の名の替え（今。v0.4.1。名は日本語の画面でも英語の字）。段ごとに、要る物（読む道・部品・試験）をその段で足す。先の段の物を先に置かない。
- 訳の鍵 `upstream-` は、server が `/api/board` の誤りの答えに書く訳（`src/upstream.rs`・`src/upstream/local_issues.rs`）。画面が組む所（`crates/app/src/i18n.rs` の `text`）の試験も使う。
- `t-` の Key の課題は、repo の字では「t- の課題」（JSON の `peer` は `task`）と書く（ほかの道具の名を書かない決まり）。

## 決まり

- push は `roster push`。worktree は `../local-issues-view-worktrees/<branch の / を - に>` に置く。
- macOS の runner は使わない。
- action は commit の SHA で、image は digest で留める。image は Docker Hub でなく ECR Public か quay.io から取る（CI と release の元の image だけ、ECR Public が断った時と取り直しを使い切った時に、同じ digest を `mirror.gcr.io` から取る。`ci/pull-image.sh --build-args`）。
- 共有の環境（動かしている `local-issues-view` の container）は、メンバーが勝手に起こす・止めない（`.claude/roles/config.jsonc` の `infra`）。手元で試す口は、TPM が分けた帯（AI-121 は `18870`〜`18879`）から取り、動かしている口（`8823`）と重ならない物にする。docs と `ci/smoke-image.sh` の既定の `18823` は例なので、手元では帯の口を `LOCAL_ISSUES_VIEW_LISTEN`・`SMOKE_PORT` で渡す。
- 公開する写し（本・README・PR）は、作り物の相手（`e2e/stub.mjs`）に向けた画面から撮る。本物の課題を写さない。
- repo の字に、ほかの道具の名と、コンピューターを指す「機械」を書かない（`ci/check-wording.sh`。この file と `.claude/` は見ない）。
