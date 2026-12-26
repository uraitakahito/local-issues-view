# 画面が読む API

画面は、ブラウザから同じ源の `/api/…` だけを読む（CSP の `connect-src 'self'`）。local-issues には server が聞き、画面の形にして返す。どの道も `GET` だけで、アクセス制御の層（`Host` が `127.0.0.1`・`localhost` でない要求を断る・時間切れは 5 秒、など）を通る。

今の段（骨）では、画面が読む道（`/api/board` など）はまだ無い。見方を足す段で、道と答えの形をここに書く。

| 道 | 中身 |
|---|---|
| `GET /healthz` | local-issues-view 自身が生きているか（版・今の時刻・埋め込んだ画面が build した物か）。local-issues には聞かない |
| `GET /licenses/<名>` | 画面と一緒に配る物の許しの文 |

## 誤りの答え

アクセス制御の層が断る答え（`Host` が違う・時間切れ など）は、header `X-Amzn-Errortype` に型の名を付け、本文を `{"message":…,"code":…,"values":{…}}` にする。`message` は日本語の字、`code` はその字の鍵、`values` は差し込む値。
