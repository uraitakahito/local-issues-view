# 変えたこと

版ごとに、画面と、読む先（local-issues）の要る版と、動かし方（設定・image）が変わったかを書く。release の workflow は、tag の版の節（`## <版>`）が無いと何も出さない（`ci/check-release-version.sh`）。出す時に、下の「未公開」の節を `## <版>` にする。

## 未公開

## 0.1.0

初めの版。結びの星図（`/`）を出す。読む先は local-issues 0.1.0 から（0.2.0 も、画面が読む `ListIssues` は同じなので読める）。

- 骨を置く（AI-121）。画面（egui を WebAssembly にした物。描くのは WebGL2 だけ）と、それを配る server（`/healthz`・画面の file・`/licenses/`・アクセス制御）。
  - 画面は `/` の 1 枚で、上の帯に製品の名と版と 3 つの見方の名（結びの星図・先回りの板・結びの織物）を並べ、本文は「課題の画面（作りかけ）」の字だけ。先回りの板（`/order`）と結びの織物（`/weave`）は「準備中」で押せない。
  - 動かし方: image `ghcr.io/uraitakahito/local-issues-view`・container の名 `local-issues-view`・口 `127.0.0.1:8823`。設定は `LOCAL_ISSUES_VIEW_LISTEN` だけ。
- 定義と API（AI-121）。local-issues の定義（Smithy）から作った呼ぶ側の crate で、課題の一覧を読む道 `GET /api/board`（課題・結び・結ぶ相手・結んでくる数）を足す。画面はまだ読まない。
  - 読む先: local-issues 0.1.0 から（`ListIssues`。読むだけ）。
  - 動かし方: 設定 `LOCAL_ISSUES_VIEW_UPSTREAM_URL`（local-issues の API の聞く先。既定 `http://127.0.0.1:8811`）を足す。container では `-e LOCAL_ISSUES_VIEW_UPSTREAM_URL=http://local-issues.box:8080` を付けて起こす。
- 案 1 結びの星図（AI-121）。`/` が `/api/board` を読み（60 秒ごとに読み直す）、課題を床の内の楕円に、ローカルでない相手（外の課題と t- の課題）を外の楕円に置き、結びを種類ごとの色の光る線で描く（自前の shader。WebGL2）。上げた課題には白い光の環と札、右の板に選んだ課題の中身（選んでいなければまとめ）、下に凡例。済みは「済みも出す」で出し、絞り（すべて・上げた・待ち・外の課題）で出す課題を絞る（選んだ課題が隠れていれば、済みを出し絞りを外す）。外の課題の link は新しいタブで開く。URL の引数 `issue=local-N`・`done=1`・`only=raised|waiting|outside`。本文の「課題の画面（作りかけ）」の字は無くした。
  - 読む先・動かし方は変わらない。
