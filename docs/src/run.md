# 動かす

Apple Container（`container` CLI）で、release の image を動かします。host（local-issues-view を動かす環境）の `127.0.0.1` だけに出し、LAN にもインターネットにも開きません。

| 物 | 値 |
|---|---|
| image | `ghcr.io/uraitakahito/local-issues-view:latest`（いちばん新しいバージョン。バージョンごとの名 `ghcr.io/uraitakahito/local-issues-view:v<version>` も在り、release に digest があります。arm64） |
| container | `local-issues-view`（`127.0.0.1:8823` → 中の 8823。メモリは Apple Container の下限の 200 MiB、CPU は 1） |
| URL | host のブラウザから `http://127.0.0.1:8823/`（画面） |
| data | 無い（DB も volume も持たない。鍵も token も持たない） |
| 記録 | `container logs local-issues-view`（起きた時の行・止める合図・断った要求の行） |

## 設定

設定は環境変数 2 つです。起きる時に 1 度読みます。形が違う・待ち受けられないなら、訳を出して起きません。空の値は、書かないのと同じです。

| 名 | 中身 | 既定 |
|---|---|---|
| `LOCAL_ISSUES_VIEW_LISTEN` | 待ち受ける所。port を `0` にすると、空いた port を OS が選び、起きた時の記録の行に出る | `127.0.0.1:8823`（image の中では `0.0.0.0:8823`。image の既定のままでよい） |
| `LOCAL_ISSUES_VIEW_UPSTREAM_URL` | local-issues の API の聞く先。`http://<host>:<port>` の形（host は英数字と `.`・`-`、port は 1〜65535。後ろの `/` 1 つは受ける。パス・`https://`・利用者の名は受けない）。画面が `/api/board` を読むたびに聞く（`ListIssues`。読むだけ。`Host: 127.0.0.1` で送る） | `http://127.0.0.1:8811`（container の外で動かす時だけ届く） |

- container の中の `127.0.0.1` は container 自身で、host の port には届きません。container で動かす時は、呼ぶ先の container の名で `LOCAL_ISSUES_VIEW_UPSTREAM_URL=http://local-issues.box:8080` と書きます（既定の network では、Apple Container の DNS が domain `box` の名を答えます。domain の付かない名では届きません）。

## 起こす

初めて作る時の 2 行です。もう `local-issues-view` の container が在る時は打ちません（名と口がぶつかって止まります）。止まっているだけなら下の「止める・起こし直す」の `container start`、バージョンを替えるなら「バージョンを上げる」です。`container system start` の後に打ちます。

```sh
container image pull ghcr.io/uraitakahito/local-issues-view:latest
container run -d --name local-issues-view -p 127.0.0.1:8823:8823 -m 200M -c 1 -e LOCAL_ISSUES_VIEW_UPSTREAM_URL=http://local-issues.box:8080 ghcr.io/uraitakahito/local-issues-view:latest
```

- local-issues より先に起こしてもかまいません（起きる時には聞きません。画面が読む時に聞きます）。

`latest` は、いちばん新しいバージョン（rc でない）を指す名で、バージョンを出すたびに、release の workflow が終わった時に替わります。バージョンを決めて起こすなら、`latest` を `v<version>`（例 `v0.1.0`）に替えて打ちます。起こしたバージョンは「確かめる」の 2 の `version` で見ます。

> [!WARNING]
> `-p` には必ず `127.0.0.1:` を書きます。`-p 8823:8823` と書くと LAN に開きます。

## 止める・起こし直す

```sh
container stop local-issues-view
container start local-issues-view
```

- host を起こし直すと止まったままになります。`container system start` の後に `container start local-issues-view` を打ち、「確かめる」をします。

<!-- 前の見出し「版を上げる」へのリンク（出した release の文と、roster の設定に取り込んだ写しに在る）の着く所。消さない。 -->
<div id="版を上げる"></div>

## バージョンを上げる

新しいバージョンは、GitHub の [release](https://github.com/uraitakahito/local-issues-view/releases) に出ます。data を持たないので、写しも移行も要りません。止めてから起こすまでの間は、画面が開けません。

1. 今のバージョンを見る: `curl -fsS http://127.0.0.1:8823/healthz` の `version`。
2. [CHANGELOG.md](https://github.com/uraitakahito/local-issues-view/blob/main/CHANGELOG.md) の、今のバージョンより後から上げるバージョンまでの節を読みます。各節の「動かし方」の行に、そのバージョンに上げる時に替える物（image・設定・container の名・口）を書いてあります。替える物があれば、5 の命令をそれに合わせます。
3. image を取り、digest を見ます:

   ```sh
   container image pull ghcr.io/uraitakahito/local-issues-view:latest
   container image inspect ghcr.io/uraitakahito/local-issues-view:latest | grep -o '"digest" *: *"sha256:[0-9a-f]*"'   # release の digest がこの中にあるか
   ```

   上げるバージョンを決めて取るなら、`latest` を `v<version>` に替えます（5 も同じ字にします）。release の digest は、`container image inspect` の `variants` の中の `digest` に出ます（`container image list` に出る digest は、Apple Container が付ける別の値です）。無ければ、起こしません。
4. 止めて消します:

   ```sh
   container stop local-issues-view
   container delete local-issues-view
   ```

5. 新しいバージョンで、「起こす」の `container run` を打ちます（3 で `v<version>` を取ったなら、末尾の `latest` も同じ字に替えます）。
6. 「確かめる」の 1〜4 をします。2 の `version` が上げたバージョンなら、上がっています。
7. 開いたままのブラウザの画面を読み込み直します。

## 戻す

前のバージョンで、「バージョンを上げる」の 3〜7 をします（data を持たないので、戻す物はありません）。3 と 5 の `latest` は戻す先のバージョン `v<version>` に替えます（`latest` はいちばん新しいバージョンを指すので、前のバージョンになりません）。

## 確かめる

1. `container list` で `local-issues-view` が `running`。
2. `curl -fsS http://127.0.0.1:8823/healthz` が `{"now":"…","status":"ok","version":"<version>","web":"built"}` の中身を返す（`version` が起こしたバージョン。**`web` が `built`**: 埋め込んだ画面が build した物。`placeholder` なら、画面の入っていない image）。これは local-issues-view 自身が生きているかで、local-issues には聞きません。
3. `lsof -nP -iTCP:8823 -sTCP:LISTEN` が `127.0.0.1:8823` だけを出す（`*:` で始まる行があれば LAN に開いている）。
4. ブラウザで `http://127.0.0.1:8823/` を開き、上の帯に「local-issues-view」とバージョンと 3 つの見方の名、その下に Issue links（課題の点と名札・結びの線・右の板）が出る。local-issues に聞けなければ、「課題を読めません」と訳が出る。出ない時は、`container logs local-issues-view` を読みます。頭の行は `local-issues-view <version> listen=0.0.0.0:8823 upstream=http://local-issues.box:8080` です。`/api/board` が読めるかは `curl -fsS http://127.0.0.1:8823/api/board` で見ます（課題の字が出るので、写しを公開する所に載せません）。

## 決まり

- **出すのは host の `127.0.0.1` だけ**: `-p` には必ず `127.0.0.1:` を書きます（上の「起こす」の注意）。container の中では `0.0.0.0:8823` で待ち受けますが、外へ出すのは host の `127.0.0.1:8823` だけです。
- **公開する写しは、作り物のデータから**: 本・README・PR に載せる画面の写しは、ブラウザの試験の偽の local-issues（`e2e/stub.mjs`）に向けた画面から撮ります。動かしている local-issues に向けた画面は、本物の課題の字が出るので、公開する所に載せません。偽の相手は `cd e2e && STUB_LISTEN=127.0.0.1:18811 node stub.mjs` で起こし、下の「手元で試す」の命令に `LOCAL_ISSUES_VIEW_UPSTREAM_URL=http://127.0.0.1:18811` を足して向けます。

## 手元で試す

手元で試す時は、port `18823` で起こします（`8823` は、動かしているサービスの port）。

```sh
ci/build-web.sh   # 画面を WebAssembly にして、サーバーが埋め込む置き場（crates/server/web/）に置く
LOCAL_ISSUES_VIEW_LISTEN=127.0.0.1:18823 cargo run --bin local-issues-view-server
```

ブラウザで `http://127.0.0.1:18823/` を開くと、画面が出ます（既定の聞く先は、動かしている local-issues の port です。公開する写しを撮る時は、上の「決まり」のとおり偽の相手に向けます）。止めるのは Ctrl-C です。

`ci/build-web.sh` を流さずに起こすと、画面の代わりの物が埋め込まれ、ブラウザには「画面を起こせません」の字が出ます。`/healthz` の `web` の欄で、どちらかが分かります（`built` か `placeholder`）。

```sh
curl -s http://127.0.0.1:18823/healthz
# {"now":"…","status":"ok","version":"0.1.0","web":"built"}
```

起きた時の記録の行には、バージョンと待ち受ける所と聞く先が出ます。

```text
local-issues-view 0.1.0 listen=127.0.0.1:18823 upstream=http://127.0.0.1:8811
```
