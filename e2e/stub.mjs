// local-issues の代わり（ブラウザの試験と、公開する写しを撮る時だけが使う。作り物の data）。答えは、定義（model/local-issues/）の
// restJson1 の形で、local-issues-view が読む操作だけに答える（ほかのパスは 404、GET でなければ 405）:
//   GET /healthz                              ok
//   GET /issues?maxResults=&nextToken=        local-issues の ListIssues: 作り物の課題 12 個（local-1〜local-12）。
//                                             並びは本物と同じ（上げた印のある課題を上げた時刻の新しい順に頭へ、その後に番号の順）。
//                                             ページは maxResults（1〜100。既定 50）ごと。読めない引数は 400
// 本物と同じく、Host が 127.0.0.1・localhost（port は問わない）でない要求は 403 で断る。
// 時刻は、起きた時刻から決める（上げた時刻は、起きた時刻の何時間か前）。
//   STUB_LISTEN  待ち受ける所（既定は 127.0.0.1:0。取れた port を、起きた行 `listen=127.0.0.1:<port>` に出す）
import { createServer } from 'node:http';

const HOUR = 3_600_000;
const STARTED = Math.floor(Date.now() / 1000) * 1000;
const iso = (millis) => new Date(millis).toISOString().replace(/\.\d{3}Z$/, 'Z');

/** 外の課題の写し（作り物）。 */
const jira = (n) => ({
  key: `EXAMPLE-${n}`, tool: 'jira', url: `https://example.atlassian.net/browse/EXAMPLE-${n}`,
  title: `見本の外の課題 ${n}`, state: n === 3 ? 'Done' : 'To Do', copiedAt: iso(STARTED - 30 * 60_000),
});
const github = (n) => ({
  key: `example/repo#${n}`, tool: 'github', url: `https://github.com/example/repo/issues/${n}`,
  title: `見本の Issue ${n}`, state: 'open', copiedAt: iso(STARTED - 30 * 60_000),
});

/** 結び 1 つ。`copy` は外の課題の写し（在れば）。 */
const link = (target, kind, copy) => (copy ? { target, kind, ref: copy } : { target, kind });

/**
 * 作り物の課題（番号・状態・上げた時刻（何時間前。無ければ null）・待ち・結び）。題は「見本の課題 A」〜「L」。
 * 結びは、相手の Key の順に並べる（本物と同じ）。
 */
const ISSUES = [
  [1, 'in_progress', null, null, [link('EXAMPLE-1', 'part_of', jira(1)), link('local-2', 'related')]],
  [2, 'todo', 5, { kind: 'build', minutes: 20 }, [link('local-3', 'blocked_by'), link('t-ab12', 'related')]],
  [3, 'waiting', null, { kind: 'deploy', minutes: 10 }, [link('example/repo#1', 'blocked_by', github(1))]],
  [4, 'todo', 2, null, [link('EXAMPLE-2', 'related', jira(2)), link('local-1', 'related')]],
  [5, 'done', null, null, [link('local-1', 'part_of')]],
  [6, 'todo', null, { kind: 'build', minutes: 45 }, [link('EXAMPLE-1', 'related', jira(1)), link('local-4', 'blocked_by')]],
  [7, 'in_progress', 9, null, [link('example/repo#2', 'related', github(2))]],
  [8, 'todo', null, null, []],
  [9, 'waiting', null, { kind: 'deploy', minutes: 30 }, [link('EXAMPLE-3', 'related', jira(3)), link('t-ab12', 'blocked_by')]],
  [10, 'done', null, null, [link('local-9', 'related')]],
  [11, 'todo', null, null, [link('local-2', 'blocked_by'), link('local-7', 'related')]],
  [12, 'todo', null, null, [link('EXAMPLE-1', 'related')]],
].map(([n, status, hoursAgo, expectedWait, links]) => {
  const created = STARTED - (13 - n) * 24 * HOUR;
  const issue = {
    key: `local-${n}`, title: `見本の課題 ${String.fromCharCode(64 + n)}`, status,
    createdAt: iso(created), createdBy: 'example-actor', updatedAt: iso(created + HOUR), updatedBy: 'example-actor',
    links,
  };
  if (hoursAgo !== null) {
    issue.raised = { at: iso(STARTED - hoursAgo * HOUR), by: 'example-ceo', words: `見本の言葉 ${n}` };
    if (n === 2) issue.raised.reason = '見本の訳';
  }
  if (expectedWait) issue.expectedWait = expectedWait;
  return issue;
});

/** 本物の並び: 上げた印のある課題を、上げた時刻の新しい順に頭へ。その後に残りを番号の順。 */
const ORDERED = [
  ...ISSUES.filter((i) => i.raised).sort((a, b) => Date.parse(b.raised.at) - Date.parse(a.raised.at)),
  ...ISSUES.filter((i) => !i.raised),
];

function send(response, status, body, headers = {}) {
  response.writeHead(status, { 'content-type': 'application/json', ...headers });
  response.end(JSON.stringify(body));
}
const error = (response, status, kind, message) => send(response, status, { message }, { 'x-amzn-errortype': kind });

/** ListIssues の 1 ページ。読めない引数なら null。 */
function issues(url) {
  const size = url.searchParams.has('maxResults') ? Number(url.searchParams.get('maxResults')) : 50;
  const token = url.searchParams.get('nextToken');
  const start = token === null ? 0 : Number(token);
  if (!Number.isInteger(size) || size < 1 || size > 100) return null;
  if (!Number.isInteger(start) || start < 1 || start >= ORDERED.length) {
    if (token !== null) return null;
  }
  const body = { issues: ORDERED.slice(start, start + size) };
  if (start + size < ORDERED.length) body.nextToken = String(start + size);
  return body;
}

const server = createServer((request, response) => {
  const url = new URL(request.url ?? '/', 'http://127.0.0.1');
  const host = (request.headers.host ?? '').replace(/:\d+$/, '');
  if (host !== '127.0.0.1' && host !== 'localhost') {
    return error(response, 403, 'Forbidden', 'Host は 127.0.0.1 か localhost だけを受ける');
  }
  if (request.method !== 'GET') return error(response, 405, 'MethodNotAllowed', 'GET だけ');
  if (url.pathname === '/healthz') return send(response, 200, { status: 'ok', version: '0.0.0', now: iso(Date.now()) });
  if (url.pathname === '/issues') {
    const body = issues(url);
    return body ? send(response, 200, body) : error(response, 400, 'ValidationException', '読めない引数');
  }
  return error(response, 404, 'NotFound', '無いパス');
});

const [host, port] = (process.env.STUB_LISTEN || '127.0.0.1:0').split(':');
server.listen(Number(port), host, () => {
  const address = server.address();
  // 起きた行（playwright.config.ts が port を読む）。port の後に空白を置く。
  console.log(`stub listen=${address.address}:${address.port} ready`);
});
