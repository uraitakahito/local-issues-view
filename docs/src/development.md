# 開発

## 道具

Rust は `rustup` で入れる（Homebrew の `rust` は `rust-toolchain.toml` を読まない）。バージョンは `rust-toolchain.toml` が決め、この repo の中で `cargo` を打つと、そのバージョンと、画面を WebAssembly にする時の target（`wasm32-unknown-unknown`）が入って使われる。

Rust のバージョンを上げる時は、`Containerfile` の build の段の image（`rust:<バージョン>-alpine`）の tag と digest も一緒に替える。この image は、Docker Hub でなく ECR Public（`public.ecr.aws/docker/library/rust`。Docker の公式の image の写し）から取る。digest は `docker buildx imagetools inspect public.ecr.aws/docker/library/rust:<バージョン>-alpine` の `Digest`。CI と release は、ECR Public が送り元の IP の月の上限（login 無しで 500 GB。GitHub の runner は IP を共用する）で断った時と、取り直しを使い切った時に、同じ digest を予備の `mirror.gcr.io/library/rust`（Google の、Docker Hub の公式の image の写し）から取って build する（`ci/pull-image.sh --build-args`）。予備は写し（cache）で、古い digest やまだ写していない digest を持たないことがあるので、替えたら `docker buildx imagetools inspect mirror.gcr.io/library/rust@<digest>` が同じ digest を返すかも見る。

CI の job `advisories` の cargo-deny は、release の binary をバージョンと checksum で固定して置く。上げる時は `.github/workflows/ci.yml` の `CARGO_DENY_VERSION` と `CARGO_DENY_SHA256` を一緒に替える（checksum は、[cargo-deny の release](https://github.com/EmbarkStudios/cargo-deny/releases) に付いている `…-x86_64-unknown-linux-musl.tar.gz.sha256` の値）。

依存の crate は、公開から 2 日たっていないバージョンを新しく選ばない（`.cargo/config.toml`。`Cargo.lock` にあるバージョンは、そのまま使う）。

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown -p local-issues-view-app -p local-issues-view-weave -- -D warnings   # wasm の時だけ build する code（2 つの画面のブラウザの入口）
cargo test --locked              # 画面（wasm）は build せず、代わりの物を埋め込んだ server で流す
cargo test --locked -p local_issues_client   # 定義の例から作った、呼ぶ側の crate の試験（既定の命令の外）
ci/gen.sh --check                # 取った定義が digest と合い、定義（model/）から作り直した crate が入れてある物と同じか（下の「呼ぶ先の定義」）
ci/check-wording.sh              # repo の字に、1 台の環境や人の手元を指す言い方と、コンピューターを指す「機械」と、ほかの道具の名が無いか
ci/test-check-wording.sh         # 上の見張りが、悪い例を当てるか
ci/test-docs-only.sh             # PR が文書だけを変えたかの判じ（ci/docs-only.sh。CI の job changes が使う）の試験
ci/test-docs-build.sh --with-mdbook   # 本の作りの検査（ci/docs-build.sh）の試験（偽の mdbook と、本物の mdbook で欠けた本の写し）
ci/test-pull-image.sh            # image の取りのやり直し（ci/pull-image.sh）の試験（偽の docker で打つ）
ci/test-push-image.sh            # release の image の置きのやり直し（ci/push-image.sh）の試験（偽の docker で打つ）
cargo deny --workspace check advisories licenses   # 依存の弱点と license（cargo-deny が要る。CI の job advisories）
ci/build-web.sh                  # 2 つの画面（egui の画面と Issue link table）を WebAssembly にして、server が埋め込む置き場に置く
(cd e2e && pnpm install --frozen-lockfile && pnpm test)   # 画面のブラウザの試験（下の「ブラウザの試験」。先に ci/build-web.sh）
ci/docs-build.sh                 # この本を作る（mdbook build docs。ERROR・WARN の行が出たら落とす）
shellcheck ci/*.sh               # ci/ の script の書き方
```

## 置き場所

| 所 | 中身 |
|---|---|
| `crates/server/` | server（package `local-issues-view`・binary `local-issues-view-server`）。`src/config.rs` 設定・`src/guard.rs` アクセス制御（時間切れも）・`src/errors.rs` 断る答えの形と字・`src/lib.rs` パス（`/healthz`・`/api/board` と、層の重ね方）と設定の既定・`src/board.rs` `/api/board`・`src/upstream.rs` 呼ぶ先を呼ぶ決まり（`Host`・待つ長さ・記録）・`src/upstream/local_issues.rs` local-issues の `ListIssues` をみな引く所・`src/web.rs` 画面を配るパス（egui の画面の `/` と見方の `/order`、Issue link table の `/weave`）・`src/licenses.rs` 許しの文のパス（`/licenses/<名>`）・`build.rs` build した画面（無ければ代わりの物）を埋め込む支度 |
| `crates/server/web-src/` | 画面の入口の HTML・style・起こす script・tab の印（egui の画面の `index.html`・`app.css`・`boot.js`、Issue link table の `weave.html`・`weave.css`・`weave-boot.js`、どちらも使う `favicon.svg`）。inline の script・`<style>` は書かない（CSP が断る。要素の `style` 属性だけは、eframe 0.38 が文字の入力の要素などの位置を書くので egui の画面の入口で許す。Issue link table の入口（`/weave`）は位置と色を CSSOM で書くので、それも許さない狭い CSP（`crates/server/src/lib.rs` の `WEAVE_CSP`）を返す。egui・eframe のバージョンを上げた時は、ブラウザの試験の「CSP の違反は 0」で、要る許しが増えていないかを見る） |
| `crates/server/web/` | build した 2 つの画面（egui の画面の `screen.js`・`screen_bg.wasm` と、Issue link table の `weave.js`・`weave_bg.wasm`）。`ci/build-web.sh` が置く（4 つのうち 1 つでも無ければ、server は 4 つとも代わりの物を埋め込む）。**git には入れない** |
| `crates/app/` | 画面（package `local-issues-view-app`。egui）。`src/lib.rs` 入口・`src/app.rs` 画面の状態と描く所（上の帯の 3 つの見方と移り・済みも出す・60 秒ごとの読み直し）・`src/chart/` Issue links（`layout.rs` 並べる計算・`glow.rs` 光る物の一覧・`draw.rs` egui で描く名札と札と凡例・`gpu.rs` と `glow.wgsl` 光る物を描く shader。wasm の時だけ）・`src/order.rs` Start order（札と時の軸と待ちの帯。egui の形だけで描く）・`src/detail.rs` 右の板（どちらの見方も使う）・`src/remote.rs` `/api/board` の頼みと答え・`src/theme.rs` 色（暗い地だけ）・`src/i18n.rs` 字の言葉（`locales/ja/main.ftl`・`locales/en/main.ftl` を埋め込む。Fluent）・`src/web.rs` ブラウザの入口（wasm の時だけ。`data-` の欄・描くのは WebGL2 だけ）。native でも build・test でき（`tests/` は egui_kittest で部品を名で引く）、eframe・wasm-bindgen は wasm の時だけの依存 |
| `crates/weave/` | Issue link table（package `local-issues-view-weave`。egui を使わない 2 つ目の wasm）。`src/loom.rs` 並べる計算（横の糸・縦の糸・結び目・右の弧の位置と、押した所）・`src/paint.rs` GPU で描く物の一覧と色・`src/state.rs` 画面の状態（`/api/board` の頼みと答え・URL の引数の替え・`data-` の欄）・`src/words.rs` 字（日本語と英語の小さな表。egui の画面の訳の file と同じ鍵は同じ字にする）。wasm の時だけ: `src/web.rs` ブラウザの入口（`start`・fetch・出来事・履歴）・`src/page.rs` canvas の上の HTML の字・`src/gl.rs` WebGL2 で描く所（shader は `src/weave.vert`・`src/weave.frag`。GLSL ES 3.00）。native でも build・test でき、wasm-bindgen・web-sys は wasm の時だけの依存 |
| `crates/core/` | 芯（package `local-issues-view-core`）。画面の名とバージョン・訳の鍵と値（`src/text.rs`）・誤りの答えの本文（`src/problem.rs`）・`/api/board` の答えの型とそれを組む計算（`src/board.rs`）・URL の引数（`src/query.rs`。3 つの見方が同じ名で使う）。画面を持たず、async でもない。server と 2 つの画面が使う（wasm でも build する） |
| `crates/local-issues-client/` | local-issues を呼ぶ側の crate（package `local_issues_client`）。`model/` の定義から `ci/gen.sh` が作った物で、**手で直さない**。server が使う |
| `model/` | 呼ぶ先の定義（Smithy）。`local-issues/` は、local-issues の release の tag の `model/model/` から取った物（`ci/gen.sh` が digest で固める）、`smithy-build.json` は呼ぶ側の crate だけを作る設定、`smithy-lock.json` は生成器とその依存の jar の一覧（`ci/gen.sh --lock` が書く） |
| `e2e/` | 画面のブラウザの試験（Playwright。下の「ブラウザの試験」）。`stub.mjs` 偽の local-issues・`tests/` 試験 |
| `ci/` | CI と手元で流す script（下の表） |
| `docs/` | この本（mdBook） |

## ブラウザの試験

`e2e/` は、画面を本物のブラウザ（Playwright の Chromium）で開く試験です。偽の local-issues（`e2e/stub.mjs`）と、同じ commit の `local-issues-view-server` を、それぞれ `127.0.0.1:0` で起こし、起きた行の `listen=` から port を読んで向けます（`e2e/playwright.config.ts`）。Node のバージョンは `e2e/.node-version`、依存は `e2e/pnpm-lock.yaml` のとおりで、公開から 2 日たっていないバージョンは入れません（`e2e/pnpm-workspace.yaml`）。

- 見る物: 開くと console の誤りと CSP の違反が無く、画面が起き（`data-state` が `ready`）、題が `local-issues-view`・ブラウザの言葉が `data-lang` に出る・canvas が WebGL2 で描いている（`getContext('webgl2')` が在り、`getContext('webgpu')` は null）・`/healthz` の `web` が `built`・Issue links が作り物の課題を読み（`data-board` が `ready`）、済みを隠して `data-issues` が 13・`data-raised` が 3、`?done=1&issue=local-2` で 16 と `data-issue` が `local-2`・絞りの数（対は 2）・Start order（`/order`）の札の並び（`data-order`）が `/api/board` の並びのまま済みを隠した物で（子は親の直後）、待ちの帯（`data-bars`）が待ちの長さの在る課題だけ（`tests/order.spec.ts`）・Issue link table（`/weave`）の横の糸（`data-rows`）が `/api/board` の並びのまま済みを隠した物で、結び目の数（`data-knots`）がローカルでない結びの数・横の糸の名が DOM の要素で字を選べる・対の札が新しいタブで開く link で、子の名を字下げし、右の板に子の数と知らせが出る・canvas が WebGL2・上の帯で見方を移っても URL の引数が残る（`tests/weave.spec.ts`）。egui の画面は canvas 1 枚なので、`document.body` の `data-` の欄を読みます。
- `/api/board` が、偽の local-issues の課題 16 個を一覧の並び（子は親の直後）で返し、ローカルでない相手を初めて出た順に 1 度ずつ並べ、対の外の課題・親・子の数を返すか（`tests/api.spec.ts`）。
- `stub.mjs` は、local-issues の `ListIssues`（作り物の課題 16 個。題は「見本の課題 A」〜「P」。上げた印・待ち・結び（ローカルの課題・t- の課題・作り物の外の課題 `EXAMPLE-1`〜`3` と `example/repo#1`〜`2`）・対（`EXAMPLE-4` と、外の課題を読めない `example/repo#3`）・親と子を混ぜる。並びは本物と同じで、`maxResults` ごとにページを分ける）に、定義の形で答えます（`/healthz` にも答える）。本物と同じく、`Host` が `127.0.0.1`・`localhost` でない要求は 403 で断ります。
- 公開の文書・README・PR に載せる写しは、作り物の相手に向けた画面から撮る。本物の課題を写さない。
- 起こす server は、既定では `cargo build` してから `target/debug/local-issues-view-server` を使います。`LOCAL_ISSUES_VIEW_E2E_SERVER` で binary を、`LOCAL_ISSUES_VIEW_E2E_CHANNEL` で入っているブラウザ（`chrome` など）を指せます。Chromium は `pnpm exec playwright install --only-shell chromium` で入れます。

## ci/ の script

| file | 中身 |
|---|---|
| `build-web.sh` | 2 つの画面（egui の画面 `crates/app` と Issue link table `crates/weave`）を、1 度の `cargo build` で WebAssembly にし、wasm-bindgen で `crates/server/web/` に置く（`screen.js`・`screen_bg.wasm` と `weave.js`・`weave_bg.wasm`）。wasm-bindgen の CLI は、`Cargo.lock` のバージョンの release の binary を、表の digest と突き合わせて取る |
| `check-wording.sh`・`test-check-wording.sh` | 字の見張りと、その試験 |
| `docs-build.sh`・`test-docs-build.sh` | この本を `mdbook build docs` で作り、ERROR・WARN の行が出たら落とす（mdbook は `\{{#include …}}` の先が無くても exit 0 で終わる。SUMMARY.md の章の file が無い時は、`book.toml` の `create-missing = false` で mdbook が落ちる）と、その試験 |
| `gen.sh` | 定義を呼ぶ先の tag から取り直し（digest で見る）、呼ぶ側の crate（`crates/local-issues-client/`）を作り直す。`--check` は取りに行かずに、入れてある定義を digest で見て、作り直した crate を入れてある物と比べる。`--lock` は `model/smithy-lock.json` を作り直す |
| `upstream.env` | 定義を取った local-issues のバージョン（`LOCAL_ISSUES_VERSION`。tag は `v<バージョン>`）。`gen.sh` が読む |
| `docs-only.sh`・`test-docs-only.sh` | PR が文書（`README.md` と `docs/` の下）だけを変えたかの判じと、その試験 |
| `pull-image.sh`・`test-pull-image.sh` | `Containerfile` の元の image と、release で置いた image を、digest で取る（取り損ねたら、取りだけをやり直す。元の image は、ECR Public が断ったら予備から取る）と、その試験 |
| `check-image.sh`・`check-licenses.sh`・`scan-binary.sh`・`image-contents.txt`・`strings-deny.txt`・`strings-allow.txt` | 出す image に入ってよい物だけが入っているか（中身の一覧・設定・許しの文の一覧・秘密の走査） |
| `smoke-image.sh` | image が空の image の中で起き、画面を配り、断るべき物を断り、止める合図で 0 で終わり、起こし直せるか（手元で流す時は、ほかの試しと口が重ならないよう、空いている口を `SMOKE_PORT` で渡す） |
| `check-release-version.sh`・`test-check-release-version.sh` | tag のバージョンが、`Cargo.toml` のバージョンと `CHANGELOG.md` の節（`## <バージョン>`）と合うか（release の workflow が使う）と、その試験 |
| `is-newest-release.sh`・`test-is-newest-release.sh` | その tag が、rc でないバージョンのうちいちばん新しいか（`latest` を付けるかの判じ）と、その試験 |
| `check-image-absent.sh`・`test-check-image-absent.sh` | そのバージョンの image がまだ registry に無いか（同じバージョンを 2 度置かない）と、その試験 |
| `push-image.sh`・`test-push-image.sh` | release の image を registry に置く（ghcr.io が「unknown blob」などで断ったら、置くだけをやり直す）と、その試験 |

## CI が流す job

| job | 中身 |
|---|---|
| `changes` | PR が文書だけを変えたかを判じる。文書だけなら、`web`・`e2e`・`image`・`advisories` を飛ばす |
| `test` | fmt・clippy（native と wasm）・`cargo test`・呼ぶ側の crate の試験（`-p local_issues_client`）・字の見張り・ci の script の試験 |
| `model` | 取った定義が digest と合い、定義から作り直した crate が入れてある物と同じか（`ci/gen.sh --check`） |
| `web` | 2 つの画面を build し、それを埋め込んだ server の試験を流す（`/healthz` の `web` が `built`） |
| `e2e` | arm64 の runner で、画面を build し、それを埋め込んだ server（debug）を、偽の local-issues（`e2e/stub.mjs`）に向けて起こし、Chromium で画面の試験を流す（落ちたら、報告と写しを残す） |
| `image` | arm64 の runner で `Containerfile` から image を作り、`ci/check-image.sh` と `ci/smoke-image.sh` で見る。元の image は `ci/pull-image.sh` で先に取る（ECR Public から。断られたら予備の `mirror.gcr.io` から。Docker Hub からは取らない） |
| `advisories` | cargo-deny で、依存の弱点と license を見る（PR ごとと、週に 1 度） |

release の tag（`v*`）では `release.yml` が image を置き、release を作る（手順は [release を出す](release.md)）。

この本は `docs.yml` が `ci/docs-build.sh` で作る（PR と main では作れるかと、欠けた本で落ちるかを見るだけ。release の tag と手動の起動で GitHub Pages に出す）。

## 呼ぶ先の定義

local-issues-view は自分の定義を持たず、local-issues の定義（Smithy）から作った呼ぶ側の crate で読みます（server が呼ぶ。画面はブラウザから同じ源の `/api` だけを読む）。

- 定義（`model/local-issues/`）は、local-issues の release の tag（バージョンは `ci/upstream.env`）の `model/model/` の file を、1 byte も変えずに取った物です。file ごとの digest は `ci/gen.sh` の `PINS` に固めてあり、`ci/gen.sh --check` は取りに行かずに、入れてある file を digest で見ます。固めた file のほかの物が folder に在っても落ちます。
- 生成した crate（`crates/local-issues-client/`）は repo に入れ、**手で直さない**。workspace の member ですが、既定の命令（`default-members`）の外で、clippy は掛けません（server の crate が引くと `cargo clippy` も見るので、`ci/gen.sh` が `lib.rs` の頭に `#![allow(clippy::all)]` を足します）。fmt は `ci/gen.sh` が `rust-toolchain.toml` の rustfmt で整えた物を、`cargo fmt --all --check` が見ます。
- `ci/gen.sh` は、作った crate の `Cargo.toml` の既定の features から TLS の client（`rustls`・`default-https-client`）を外し、`publish = false` を足します（呼ぶのは `http://` だけ。HTTP の client は server が渡す）。
- 生成器のバージョンは `model/smithy-build.json`（Maven の物）と `ci/gen.sh`（Smithy の CLI と digest）に書きます（Smithy の CLI はバージョンと digest を固めて取る・Maven の物は公開から 2 日たった物だけ・jar は `model/smithy-lock.json` の一覧と sha1 で取る）。`ci/gen.sh` が要る物: `curl`・`unzip`・`jq`・`shasum` か（`sha256sum` と `sha1sum`）・`rustfmt`。
- 定義の注には、呼ぶ先の文書の字（ほかの道具の名など）が入るので、`model/local-issues/` と、作った crate は、字の見張り（`ci/check-wording.sh`）の外に置きます。

### 呼ぶ先のバージョンを上げる時

1. `ci/upstream.env` の `LOCAL_ISSUES_VERSION` を替える。
2. その tag の `model/model/` の file の sha256 を取り、`ci/gen.sh` の `PINS` の digest を替える（file が増えた・減った時は、行も合わせる）。
3. `ci/gen.sh` を流す（tag から定義を取り直し、digest を見て、crate を作り直す）。取った定義と作り直した crate を、同じ commit に入れる。呼ぶ先の生成器のバージョン（`model/smithy-build.json`）が替わっていれば、ここの `model/smithy-build.json` も合わせ、`ci/gen.sh --lock` で一覧を作り直す。
4. `cargo test --locked` と `cargo test --locked -p local_issues_client` を流し、PR を出す。
