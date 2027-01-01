# 画面の字（日本語）。英語の字は ../en/main.ftl に、同じ鍵で置く（tests/locales.rs が、鍵と変数の名を突き合わせる）。
# 引数（{ $名 }）は画面が埋める。鍵のうち、upstream- で始まる物は、server が答えに書く訳の鍵。

# 画面の頭
version = バージョン { $version }

# 見方（上の帯）。名は英語の画面と同じ字（0.4.1 から）
view-chart = Issue links
view-order = Start order
view-weave = Issue link table
show-done = 済みも出す
filter = 絞り
filter-all = すべて
filter-raised = 上げた
filter-waiting = 待ち
filter-outside = 外の課題
filter-paired = 対

# Start order
order-list = 先に始める順
order-axis = 今から始めた時の待ちの見込み
order-now = 今
order-tick = { $hours } 時間後
order-raised = 上げた: { $words }
order-wait-build = build の待ち { $length }
order-wait-deploy = 置く・起こし直す待ち { $length }
order-wait-other = 待ち { $length }
order-bar = { $key } の待ち { $length }
order-minutes = { $minutes } 分
order-hours = { $hours } 時間
order-hours-minutes = { $hours } 時間 { $minutes } 分
order-legend-bar = 橙の帯 = 今から始めた時の待ちの見込み
order-legend-child = 字下げした札 = 子の課題

# 課題の読み
chart-loading = 課題を読んでいます…
chart-failed = 課題を読めません
chart-stale = 読み直せません（{ $why }）。前に読めた物を出しています
chart-empty = 出す課題がありません

# 課題の状態
status-todo = 未着手
status-in-progress = 進行中
status-waiting = 待ち
status-done = 済み

# 結びの種類
link-related = 関わる
link-part-of = 分けた一部
link-blocked-by = 待たされる

# ローカルでない相手
peer-jira = Jira
peer-github = GitHub
peer-task = t- の課題
peer-external = ほかの外の課題

# 凡例
legend-chord = 内の弦 = ローカルの課題どうし
legend-raised = 白い環 = 上げた課題
legend-parent = 親から子
legend-warn = 橙の縁 = 外の課題を読めない対・親が済んで開いた子

# 上げた印
raised-tag = 上げた: { $key }（{ $why }）
raised-by = 上げた（{ $by }）

# 右の板（選んだ課題）
detail-words = 上げた言葉: { $words }
detail-reason = 上げた訳: { $reason }
wait-build = build の待ち（{ $minutes } 分）
wait-deploy = 置く・起こし直す待ち（{ $minutes } 分）
wait-other = 待ち（{ $minutes } 分）
detail-links = 結び { $count } つ
detail-no-links = 結びはありません
detail-missing = { $key }（一覧に無い）
detail-incoming = 結んでくる課題 { $count }
detail-pair = 対の外の課題（正本）
detail-pair-state = 外の状態: { $state }
detail-pair-copied = { $length }前に写した
detail-pair-lost = 外の課題を読めない
detail-pair-source = 対の状態は外の課題から（ここでは替えない）
detail-parent = 親
detail-parent-done = 親は済み。この課題は開いたまま
detail-children = 子 { $count } つのうち { $done } つ済み
detail-children-done = 子はみな済み。外の課題を替える時
detail-close = 選びを外す
read-only = 読むだけ。上げる・下げる・結ぶのは local-issues で

# 右の板（まとめ）
summary-issues = 課題 { $count } 個
summary-raised = 上げた課題 { $count } 個
summary-no-raised = 上げた課題はありません
summary-hint = 課題を押すと、ここに中身を出します

# 並べる字の区切り
list-separator = ・

# server を読めない
server-unreachable = server に届きません
server-returned = server が { $status } を返しました
server-unreadable = server の答えを読めません

# 呼ぶ先を読めない（server が答えに書く訳）
upstream-slow = 時間内に答えがありません
upstream-unreachable = つながりません
upstream-unreadable = 答えを読めません
upstream-returned = { $status } が返りました
upstream-next-page = 続きを断られました（{ $detail }）
upstream-endless = 続きが終わりません（{ $pages } ページで止めました）
upstream-failed = { $service } に聞けません（{ $why }）。少し待ってから読み直してください
