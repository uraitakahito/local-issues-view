# local-issues-view

HUMAN と AI だけが使うローカルの課題管理（[local-issues](https://github.com/uraitakahito/local-issues)）を見せる画面。見方は 3 つ: 結びの星図（`/`）・先回りの板（`/order`）・結びの織物（`/weave`）。データは local-issues の API から読むだけで、課題の中身はこの repo に入れません。結びの星図と先回りの板は egui の画面、結びの織物は WebGL2 で糸と結び目を描き、字を HTML で重ねる別の画面です。

A screen that shows a local issue tracker used only by the HUMAN and AI agents ([local-issues](https://github.com/uraitakahito/local-issues)) in three views: a star chart of links (`/`), an order board for starting long waits early (`/order`) and a weave of links (`/weave`). It only reads the local-issues API and keeps no issue contents in this repository. The star chart and the order board are an egui screen; the weave is a separate screen that draws threads and knots with WebGL2 and puts its text in HTML.
