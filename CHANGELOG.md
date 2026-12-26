# 変えたこと

版ごとに、画面と、読む先（local-issues）の要る版と、動かし方（設定・image）が変わったかを書く。release の workflow は、tag の版の節（`## <版>`）が無いと何も出さない（`ci/check-release-version.sh`）。出す時に、下の「未公開」の節を `## <版>` にする。

## 未公開

- 骨を置く（AI-121）。画面（egui を WebAssembly にした物。描くのは WebGL2 だけ）と、それを配る server（`/healthz`・画面の file・`/licenses/`・アクセス制御）。
  - 画面は `/` の 1 枚で、上の帯に製品の名と版と 3 つの見方の名（結びの星図・先回りの板・結びの織物）を並べ、本文は「課題の画面（作りかけ）」の字だけ。先回りの板（`/order`）と結びの織物（`/weave`）は「準備中」で押せない。
  - まだ local-issues を読まない（読む道 `/api/…` は、見方を足す段で足す）。
  - 動かし方: image `ghcr.io/uraitakahito/local-issues-view`・container の名 `local-issues-view`・口 `127.0.0.1:8823`。設定は `LOCAL_ISSUES_VIEW_LISTEN` だけ。
