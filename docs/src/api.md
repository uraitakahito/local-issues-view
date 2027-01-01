# 画面が読む API

画面は、ブラウザから同じ源の `/api/…` だけを読む（CSP の `connect-src 'self'`）。local-issues には server が聞き、画面の形にして返す。どの道も `GET`（と `HEAD`）だけで、アクセス制御の層（`Host` が `127.0.0.1`・`localhost` でない要求を断る・時間切れは 5 秒、など）を通る。答えは控えない（聞かれるたびに local-issues に聞き直す）。

| 道 | 中身 |
|---|---|
| `GET /api/board` | 課題と結び。下の節 |
| `GET /healthz` | local-issues-view 自身が生きているか（バージョン・今の時刻・埋め込んだ画面が build した物か）。local-issues には聞かない |
| `GET /licenses/<名>` | 画面と一緒に配る物の許しの文 |

## `GET /api/board`

local-issues の課題の一覧（`ListIssues`）を、1 ページ 100 で、次のページの印をたどってみな引き（100 ページまで）、課題と結ぶ相手にして返す。引数は無い（URL の引数は読まない）。済みの課題も返す（絞るのは画面）。local-issues には絞り（`status`・`linkedTo`）を渡さず、`Host: 127.0.0.1` で聞く。

### 答え

```json
{
  "asOf": 1798283100000,
  "issues": [
    {
      "key": "local-4",
      "title": "見本の課題 D",
      "status": "todo",
      "createdAt": 1797505200000,
      "raised": {"at": 1798275900000, "by": "example-ceo", "words": "見本の言葉 4"},
      "links": [
        {"target": "EXAMPLE-2", "kind": "related", "peer": "external"},
        {"target": "local-1", "kind": "related", "peer": "local"}
      ],
      "incoming": 1
    },
    {
      "key": "local-3",
      "title": "見本の課題 C",
      "status": "waiting",
      "createdAt": 1797418800000,
      "expectedWait": {"kind": "deploy", "minutes": 10},
      "links": [{"target": "example/repo#1", "kind": "blocked_by", "peer": "external"}],
      "incoming": 1
    },
    {
      "key": "local-13",
      "title": "見本の課題 M",
      "status": "in_progress",
      "createdAt": 1797591600000,
      "links": [],
      "incoming": 0,
      "counterpart": {
        "key": "EXAMPLE-4",
        "tool": "jira",
        "url": "https://example.atlassian.net/browse/EXAMPLE-4",
        "state": "In Progress",
        "copiedAt": 1798281300000
      },
      "children": 2,
      "childrenDone": 1
    },
    {
      "key": "local-14",
      "title": "見本の課題 N",
      "status": "done",
      "createdAt": 1797678000000,
      "links": [],
      "incoming": 0,
      "parent": "local-13"
    }
  ],
  "peers": [
    {
      "target": "EXAMPLE-2",
      "kind": "external",
      "tool": "jira",
      "url": "https://example.atlassian.net/browse/EXAMPLE-2",
      "title": "見本の外の課題 2",
      "state": "To Do",
      "from": ["local-4"]
    },
    {"target": "t-ab12", "kind": "task", "from": ["local-2", "local-9"]}
  ]
}
```

- 時刻（`asOf`・`createdAt`・`raised.at`）は、みな UNIX のミリ秒。`asOf` は、server が読み終えた時刻。
- `issues` の並びは、local-issues の一覧の並び（上げた印 `raised` のある課題を、上げた時刻の新しい順に頭へ。その後に残りを番号の順）で、子の課題（`parent` の在る課題）だけを親の直後に寄せる（兄弟は一覧の並びのまま。子の子は、その子の直後）。上げた子は、頭の所のまま。親が一覧に無い子と、親の輪（local-issues は断る）に入った課題は、一覧の所のまま。画面は並べ替えない。
- `status` は `todo`・`in_progress`・`waiting`・`done`。`raised`（`at`・`by`・`words`、在れば `reason`）と `expectedWait`（`kind` は `build` か `deploy`。local-issues が知らない字を返せば `other`（画面は「待ち」とだけ出す）。`minutes` は分）は、無ければ欄ごと無い。
- `links` は、その課題から相手への結び（local-issues の並びのまま。相手の Key の順）。`kind` は `related`・`part_of`・`blocked_by`。`peer` は相手の種類で、Key の形で決める: `local`（`local-<数>`）・`task`（`t-` と、小文字の英数字 4 つ）・`external`（ほかのみな。Jira の `ABC-12`・GitHub の `owner/repo#12` など）。
- `incoming` は、ほかのローカルの課題のうち、その課題に結んでいる物の数（1 つの課題からの結びは、種類が違っても 1 つに数える。自分への結びは数えない）。
- `counterpart` は、対の外の課題（Jira・GitHub の共有の課題。正本）。`key` は外の課題の Key、`tool`・`url`・`state`・`copiedAt` は local-issues が持つ写し（道具・URL・外の状態の字・写した時刻）で、写しが無ければ 4 つとも欄ごと無い（`url` は、`http://`・`https://` で始まらなければ欄ごと無い）。`lostAt` は、外の課題を読めないと書かれた時刻（読めれば欄ごと無い）。対の課題の題と状態は、local-issues が外の課題から写した物。対でなければ、`counterpart` は欄ごと無い。
- `parent` は親の課題の番号（無ければ欄ごと無い）。`children`・`childrenDone` は、その課題を親に持つ一覧の課題の数と、そのうち済みの数（孫は数えない。0 なら欄ごと無い）。親が済んでも、子は閉じない。
- 対・親の欄は、local-issues 0.3.0 から。前のバージョンの local-issues の答えには無いので、`counterpart`・`parent`・`children`・`childrenDone` は欄ごと無く、並びは一覧のまま（今の画面もそのまま描く）。
- `peers` は、ローカルでない相手（`task` と `external`）を、初めて出た順（課題の並び、その中の結びの並び）に 1 度ずつ並べた物（対の外の課題は、結びでないので入れない）。`from` は、その相手に結んでいるローカルの課題の番号（課題の並びの順に 1 度ずつ）。外の課題の写し（`tool`・`url`・`title`・`state`）は、どれかの課題の結びに local-issues の写しが在れば、初めの物を使う。無ければ、4 つとも欄ごと無い。
- local-issues の答えが読めない（番号が `local-<数>` の形でない・状態や結びの種類が上の字でない・時刻が入らないか 0・待つ分が 1〜1440 の外・上げた人や言葉が空・写しの道具や URL が空・親の番号が `local-<数>` の形でない・対の Key が空・対の写しの写した時刻や読めない印の時刻が入らないか 0）時は、誤りの答え（訳 `upstream-unreadable`）。途中までの課題は返さない（`incoming`・`peers`・子の数と並びが、みなを読まないと決まらないため）。

### 誤り

local-issues に聞けなければ、503 `Unavailable` で、訳は `upstream-failed`（値 `service` は `local-issues`、`why` は下の訳のどれか）。画面は引数を渡さないので、400 は返さない。

| 訳 | わけ |
|---|---|
| `upstream-unreachable` | つながらない |
| `upstream-slow` | 4 秒（ページのみなを読み終えるまで）で答えが揃わない |
| `upstream-returned` | 2xx でない状態が返った（`status`。`Host` を断られた 403 など） |
| `upstream-unreadable` | 答えを読めない |
| `upstream-next-page` | 次のページの印を断られた（`detail` は local-issues の訳の字） |
| `upstream-endless` | ページが終わらない（100 ページを超えた・同じ次の印が 2 度返った。`pages` は 100） |

## 誤りの答え

画面が読む道が断る時は、header `X-Amzn-Errortype` に型の名を付け、本文を `{"message":…,"why":…}` にする。`why` は訳の鍵と値で、画面が選んだ言語で組む。`message` は `curl` や記録で読むための字（鍵と値を並べた物）。

```json
{"message":"upstream-failed (service: local-issues; why: upstream-slow)","why":{"key":"upstream-failed","values":{"service":"local-issues","why":{"key":"upstream-slow"}}}}
```

アクセス制御の層が断る答え（`Host` が違う・時間切れ など）は、header `X-Amzn-Errortype` に型の名を付け、本文を `{"message":…,"code":…,"values":{…}}` にする。`message` は日本語の字、`code` はその字の鍵、`values` は差し込む値。
