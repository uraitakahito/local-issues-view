# The screen's text in English. The Japanese text is in ../ja/main.ftl under the same keys (tests/locales.rs checks that
# both files have the same keys and variables). The screen fills in the arguments ({ $name }). Keys starting with
# upstream- are written by the server in its answers.

# The header
version = Version { $version }

# Views (the top bar)
view-chart = Star chart of links
view-order = Order board
view-weave = Weave of links
view-soon = { $view } (coming soon)

# The body
skeleton = The issues screen (work in progress)

# Separator for lists
list-separator = { ", " }

# Cannot read the services (written by the server)
upstream-slow = no answer in time
upstream-unreachable = cannot connect
upstream-unreadable = unreadable answer
upstream-returned = returned { $status }
upstream-next-page = refused the next page ({ $detail })
upstream-endless = the pages do not end (stopped at { $pages } pages)
upstream-failed = Cannot ask { $service } ({ $why }). Wait a little and reload
