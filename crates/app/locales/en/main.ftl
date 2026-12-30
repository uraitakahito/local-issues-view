# The screen's text in English. The Japanese text is in ../ja/main.ftl under the same keys (tests/locales.rs checks that
# both files have the same keys and variables). The screen fills in the arguments ({ $name }). Keys starting with
# upstream- are written by the server in its answers.

# The header
version = Version { $version }

# Views (the top bar)
view-chart = Star chart of links
view-order = Order board
view-weave = Weave of links
show-done = Show done
filter = Only
filter-all = All
filter-raised = Raised
filter-waiting = Waiting
filter-outside = Linked outside
filter-paired = Paired

# The order board
order-list = Start in this order
order-axis = Expected wait if started now
order-now = now
order-tick = +{ $hours } h
order-raised = Raised: { $words }
order-wait-build = build wait { $length }
order-wait-deploy = deploy or restart wait { $length }
order-wait-other = wait { $length }
order-bar = { $key } wait { $length }
order-minutes = { $minutes } min
order-hours = { $hours } h
order-hours-minutes = { $hours } h { $minutes } min
order-legend-bar = orange bar = expected wait if started now
order-legend-child = indented cards = child issues

# Reading the issues
chart-loading = Loading the issues…
chart-failed = Cannot read the issues
chart-stale = Cannot reload ({ $why }). Showing what was read before
chart-empty = No issues to show

# Issue status
status-todo = To do
status-in-progress = In progress
status-waiting = Waiting
status-done = Done

# Link kinds
link-related = Related
link-part-of = Part of
link-blocked-by = Blocked by

# Peers that are not local
peer-jira = Jira
peer-github = GitHub
peer-task = t- task
peer-external = Other external

# Legend
legend-chord = Inner chords = between local issues
legend-raised = White rings = raised issues
legend-parent = Parent to child
legend-warn = Orange edges = outside issue unreadable, or parent done and child open

# Raised
raised-tag = Raised: { $key } ({ $why })
raised-by = Raised (by { $by })

# The right panel (the selected issue)
detail-words = Words: { $words }
detail-reason = Reason: { $reason }
wait-build = Waiting for a build ({ $minutes } min)
wait-deploy = Waiting for a deploy ({ $minutes } min)
wait-other = Waiting ({ $minutes } min)
detail-links = { $count } links
detail-no-links = No links
detail-missing = { $key } (not in the list)
detail-incoming = Linked from { $count } issues
detail-pair = Outside issue (the source)
detail-pair-state = State outside: { $state }
detail-pair-copied = Copied { $length } ago
detail-pair-lost = Cannot read the outside issue
detail-pair-source = The state comes from the outside issue (not changed here)
detail-parent = Parent
detail-parent-done = The parent is done. This issue is still open
detail-children = { $done } of { $count } children done
detail-children-done = All children are done. Time to update the outside issue
detail-close = Clear selection
read-only = Read only. Raise, lower and link in local-issues

# The right panel (summary)
summary-issues = { $count } issues
summary-raised = { $count } raised issues
summary-no-raised = No raised issues
summary-hint = Click an issue to see it here

# Separator for lists
list-separator = { ", " }

# Cannot read the server
server-unreachable = Cannot reach the server
server-returned = The server returned { $status }
server-unreadable = Cannot read the server's answer

# Cannot read the services (written by the server)
upstream-slow = no answer in time
upstream-unreachable = cannot connect
upstream-unreadable = unreadable answer
upstream-returned = returned { $status }
upstream-next-page = refused the next page ({ $detail })
upstream-endless = the pages do not end (stopped at { $pages } pages)
upstream-failed = Cannot ask { $service } ({ $why }). Wait a little and reload
