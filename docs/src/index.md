# はじめに

local-issues-view は、CEO と AI だけが使うローカルの課題管理（local-issues）の課題と結びを見せる画面。データは local-issues の API から読むだけ。

見方は 3 つで、段ごとに順に足す（[画面](screen.md)）。今は定義と API の段で、server は local-issues を読む道（`/api/board`）を持つが、画面はまだ `/` の 1 枚に、見方の名を並べた上の帯と、作りかけの字だけを出す。起こし方は [動かす](run.md)、版の出し方は [release を出す](release.md)、作り方は [開発](development.md) にある。

- 画面は egui で書き、WebAssembly にしてブラウザで動かす。描くのは WebGL2 だけ（WebGPU は使わない）。
- サーバー（`local-issues-view-server`）は、画面の file を配り、`/healthz` に答え、local-issues の課題の一覧を読んで画面の形にした物を `/api/board` で返す（[画面が読む API](api.md)）。local-issues には読むだけで、書かない。画面は、同じ源の `/api/…` だけを読む。既定では `127.0.0.1` で待ち受け、host の中からだけ届く。
- データは持たない。鍵も token も持たない。
- license は MIT。
