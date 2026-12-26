# 変えたこと

版ごとに、画面と、読む先（local-issues）の要る版と、動かし方（設定・image）が変わったかを書く。release の workflow は、tag の版の節（`## <版>`）が無いと何も出さない（`ci/check-release-version.sh`）。出す時に、下の「未公開」の節を `## <版>` にする。

## 未公開

- 案 3 結びの織物（`/weave`。AI-121）。egui を使わない 2 つ目の wasm（`crates/weave`）で、WebGL2 に直に描く（GLSL ES 3.00）。横の糸がローカルの課題（`/api/board` の並びのまま。済みは隠す）、縦の糸がローカルでない相手（外の課題と t- の課題。糸の下に結ぶ課題の数）、交わる所の光る結び目が結び（色は結びの種類）、ローカルの課題どうしの結びは右の端を括る弧。上げた課題は白く太い糸、待ちの課題の糸はゆっくり明滅する。地は紫の夜。字（上の帯・糸の名・右の板・凡例）は canvas の上の HTML なので、選べて検索できる。済み・絞り・選び（`done=1`・`only=`・`issue=`）と右の板はほかの見方と同じ。上の帯の「結びの織物」は押せるようになり、URL の引数をそのままに `/weave` を開く（「準備中」の字は外した）。
- server: `/weave` で結びの織物の入口（`/` の CSP から要素の `style` 属性の許しを除いた、狭い CSP）と、その style・起こす script・wasm（`/weave.css`・`/weave-boot.js`・`/weave.js`・`/weave_bg.wasm`）を配る。許しの文に `local-issues-view-weave.third-party.txt` を足した（image の `/licenses` は file 7 つ。`/licenses/` でも返す）。
- 先回りの板: 札の字は札の中で切る（窓が狭くて札を縮めた時に、長い上げた言葉が時の軸と帯に重ならない）。
- 結びの織物: 糸の名・絞り・「済みも出す」の箱を、キーボードで続けて選べる（描き直した後も focus を同じ物に戻す）。canvas の裏の大きさは WebGL の描く枠の上限で止める（課題が多くても糸が字とずれない）。
- 2 つの画面: 外の課題の写しの URL は、`http://`・`https://` で始まる物だけを link にする（ほかは字だけ出す）。
- URL の引数を読む所（`query`）を、2 つの画面が使うので芯（`crates/core`）に移した。
- ブラウザの試験が読む欄に、結びの織物の `data-rows`・`data-columns`・`data-knots`・`data-arcs` を足した（`data-view` は `weave` も）。

## 0.2.0

案 2 先回りの板を足した版（AI-121）。

- 先回りの板（`/order`）。`/api/board` の並び（上げた課題が頭）のまま、先に始める順の札（並びの番号・Key と題・状態・上げた言葉と白い環・待ちの種類と長さ・結ぶ外の課題と t- の課題）を並べ、右の今からの時の軸に、待ちの長さが在る課題だけ（済みは除く）、今から始めた時に待ちが明けるまでの帯を描く（egui の形だけ。窓が狭い時は札を縮める）。済み・絞り・選び（`done=1`・`only=`・`issue=`）と右の板は結びの星図と同じ。
- 上の帯: 結びの星図と先回りの板を、URL の引数をそのままに移る（履歴に積む）。結びの織物（`/weave`）は、まだ「準備中」。
- server: `/order` でも画面の入口を配る。
- 読む先: local-issues 0.1.0 から（`ListIssues`。読むだけ）。呼ぶ側の crate は local-issues の定義 v0.2.1 から作り直した（`ListIssues` とその形は 0.1.0 と同じ）。
- 動かし方: 0.1.0 と同じ（image・container の名・口・設定）。

## 0.1.0

初めの版（AI-121）。

- 結びの星図（`/`）。`/api/board` を読み（60 秒ごとに読み直す）、課題を床の内の楕円に、ローカルでない相手（外の課題と t- の課題）を外の楕円に置き、結びを種類ごとの色の光る線で描く（自前の shader。描くのは WebGL2 だけ）。上げた課題には白い光の環と札、右の板に選んだ課題の中身（選んでいなければまとめ）、下に凡例。済みは「済みも出す」で出し、絞り（すべて・上げた・待ち・外の課題）で出す課題を絞る（選んだ課題が隠れていれば、済みを出し絞りを外す）。外の課題の link は新しいタブで開く。URL の引数 `issue=local-N`・`done=1`・`only=raised|waiting|outside`。
- 上の帯に 3 つの見方の名を並べる。先回りの板（`/order`）と結びの織物（`/weave`）は「準備中」で押せない。
- server: 画面の file・`/healthz`・`/licenses/`・アクセス制御と、課題の一覧を読む道 `GET /api/board`（課題・結び・結ぶ相手・結んでくる数）。
- 読む先: local-issues 0.1.0 から（`ListIssues`。読むだけ。0.2.0 も、`ListIssues` とその形は同じなので読める）。
- 動かし方: image `ghcr.io/uraitakahito/local-issues-view`・container の名 `local-issues-view`・口 `127.0.0.1:8823`。設定は `LOCAL_ISSUES_VIEW_LISTEN`（既定 `127.0.0.1:8823`）と `LOCAL_ISSUES_VIEW_UPSTREAM_URL`（local-issues の API の聞く先。既定 `http://127.0.0.1:8811`。container では `http://local-issues.box:8080`）。
