# はじめに

local-issues-view は、HUMAN と AI だけが使うローカルの課題管理（local-issues）の課題と結びを見せる画面。データは local-issues の API から読むだけ。

見方は 3 つ（[画面](screen.md)）: `/` の Issue links（server の `/api/board` を読み、課題と結びを床の楕円の上に光る点と線で描く）・`/order` の Start order（同じ `/api/board` を読み、先に始める順の札と、今からの待ちの見込みの帯を並べる）・`/weave` の Issue link table（同じ `/api/board` を読み、ローカルの課題を行に、外の課題と t- の課題を列にして、結びを交わる所の丸で描く）。起こし方は [動かす](run.md)、バージョンの出し方は [release を出す](release.md)、作り方は [開発](development.md) にある。

- 画面は egui で書き、WebAssembly にしてブラウザで動かす。描くのは WebGL2 だけ（WebGPU は使わない）。
- サーバー（`local-issues-view-server`）は、画面の file を配り、`/healthz` に答え、local-issues の課題の一覧を読んで画面の形にした物を `/api/board` で返す（[画面が読む API](api.md)）。local-issues には読むだけで、書かない。画面は、同じ源の `/api/…` だけを読む。既定では `127.0.0.1` で待ち受け、host の中からだけ届く。
- データは持たない。鍵も token も持たない。
- license は MIT。
