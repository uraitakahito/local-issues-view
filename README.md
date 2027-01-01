# local-issues-view

HUMAN と AI だけが使うローカルの課題管理（[local-issues](https://github.com/uraitakahito/local-issues)）を見せる画面。見方は 3 つ: Issue links（`/`）・Start order（`/order`）・Issue link table（`/weave`）。データは local-issues の API から読むだけで、課題の中身はこの repo に入れません。Issue links と Start order は egui の画面、Issue link table は WebGL2 で糸と結び目を描き、字を HTML で重ねる別の画面です。

A screen that shows a local issue tracker used only by the HUMAN and AI agents ([local-issues](https://github.com/uraitakahito/local-issues)) in three views: a star chart of links (`/`), an order board for starting long waits early (`/order`) and a weave of links (`/weave`). It only reads the local-issues API and keeps no issue contents in this repository. The star chart and the order board are an egui screen; the weave is a separate screen that draws threads and knots with WebGL2 and puts its text in HTML.
