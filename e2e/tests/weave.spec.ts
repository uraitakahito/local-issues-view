// Issue link table（/weave。egui を使わない 2 つ目の wasm）を、本物の local-issues-view-server を相手に、local-issues の代わり
// （stub.mjs の作り物の課題 16 個。済みは local-5・local-10・local-14。対は local-13・local-16）を読ませて、本物のブラウザで開く。
// 字は HTML なので、横の糸の名などは DOM の要素として引ける。糸と結び目は canvas（WebGL2）なので、画面が `document.body` に書く
// `data-` の欄（crates/weave/src/web.rs の write）を見る。
import { expect, test } from '@playwright/test';
import { body, collectProblems, openReady } from './helpers';

type Link = { target: string; kind: string; peer: string };
type Issue = { key: string; status: string; links: Link[] };
type Peer = { target: string; from: string[] };

test('横の糸は /api/board の並びのまま（済みを隠す）で、結び目はローカルでない結びの数（WebGL2 で描き、console の誤りは 0）', async ({ page, request }) => {
  const problems = collectProblems(page);
  const board = await (await request.get('/api/board')).json();
  const open: Issue[] = board.issues.filter((issue: Issue) => issue.status !== 'done');
  const keys = new Set(open.map((issue) => issue.key));
  const outside = open.flatMap((issue) => issue.links.filter((link) => link.peer !== 'local'));
  const columns = (board.peers as Peer[]).filter((peer) => peer.from.some((key) => keys.has(key)));
  await openReady(page, '/weave');
  await expect(page).toHaveTitle('local-issues-view');
  await expect(body(page)).toHaveAttribute('data-view', 'weave');
  await expect(body(page)).toHaveAttribute('data-lang', 'ja');
  await expect(body(page)).toHaveAttribute('data-board', 'ready');
  await expect(body(page)).toHaveAttribute('data-rows', open.map((issue) => issue.key).join(','));
  await expect(body(page)).toHaveAttribute('data-issues', String(open.length));
  await expect(body(page)).toHaveAttribute('data-raised', '3');
  await expect(body(page)).toHaveAttribute('data-knots', String(outside.length));
  await expect(body(page)).toHaveAttribute('data-columns', columns.map((peer) => peer.target).join(','));
  // 作り物の課題: 頭は上げた 3 つ。
  await expect(body(page)).toHaveAttribute('data-rows', /^local-4,local-2,local-7,/);
  // 横の糸の名は、DOM の要素で、並びも同じ。
  await expect(page.locator('#rows li .key')).toHaveText(open.map((issue) => issue.key));
  const contexts = await page.locator('canvas#screen').evaluate((canvas: HTMLCanvasElement) => ({
    webgl2: canvas.getContext('webgl2') !== null,
    webgpu: canvas.getContext('webgpu') !== null,
  }));
  expect(contexts).toEqual({ webgl2: true, webgpu: false });
  expect(problems).toEqual([]);
});

test('字は HTML なので選べる（横の糸の名を選んで、選んだ字を読める）', async ({ page }) => {
  const problems = collectProblems(page);
  await openReady(page, '/weave');
  await expect(body(page)).toHaveAttribute('data-board', 'ready');
  const title = page.locator('#rows li[data-pick="local-4"] .title');
  await expect(title).toHaveText('見本の課題 D');
  await title.selectText();
  // 選びの字は、行の中の並び（Key と題）ごと読めればよい（行の箱の形で、選びの端が Key まで広がることがある）。
  expect(await page.evaluate(() => window.getSelection()?.toString())).toContain('見本の課題 D');
  // 字を選んだだけでは、課題を選ばない。
  await expect(body(page)).toHaveAttribute('data-issue', '');
  expect(problems).toEqual([]);
});

test('糸の名を押すと選び、右の板に中身を出して URL に残す。済みと絞りも URL の引数で替わる', async ({ page }) => {
  const problems = collectProblems(page);
  await openReady(page, '/weave');
  await expect(body(page)).toHaveAttribute('data-board', 'ready');
  await page.locator('#rows li[data-pick="local-2"]').click();
  await expect(body(page)).toHaveAttribute('data-issue', 'local-2');
  await expect(page).toHaveURL(/\/weave\?issue=local-2$/);
  await expect(page.locator('#detail h2.key')).toHaveText('local-2');
  await expect(page.locator('#rows li[data-pick="local-2"]')).toHaveAttribute('aria-pressed', 'true');
  await page.locator('#done').check();
  await expect(body(page)).toHaveAttribute('data-issues', '16');
  await expect(page).toHaveURL(/\/weave\?issue=local-2&done=1$/);
  await page.locator('button[data-only="waiting"]').click();
  await expect(body(page)).toHaveAttribute('data-rows', 'local-2,local-3,local-6,local-9');
  // 戻るで、前の URL の状態に戻る。
  await page.goBack();
  await expect(body(page)).toHaveAttribute('data-issues', '16');
  expect(problems).toEqual([]);
});

test('キーボードで糸の名を選ぶと、描き直した後も focus は同じ糸の名に残り、続けて選べる', async ({ page }) => {
  const problems = collectProblems(page);
  await openReady(page, '/weave');
  await expect(body(page)).toHaveAttribute('data-board', 'ready');
  await page.locator('#rows li[data-pick="local-2"]').focus();
  await page.keyboard.press('Enter');
  await expect(body(page)).toHaveAttribute('data-issue', 'local-2');
  await expect(page.locator('#rows li[data-pick="local-2"]')).toBeFocused();
  // 続けて Tab で次の糸の名へ移り、空白で選べる。
  await page.keyboard.press('Tab');
  await page.keyboard.press(' ');
  await expect(body(page)).not.toHaveAttribute('data-issue', 'local-2');
  const picked = await body(page).getAttribute('data-issue');
  await expect(page.locator(`#rows li[data-pick="${picked}"]`)).toBeFocused();
  // 「済みも出す」の箱も、押した後に focus が残る。
  await page.locator('#done').focus();
  await page.keyboard.press(' ');
  await expect(body(page)).toHaveAttribute('data-issues', '16');
  await expect(page.locator('#done')).toBeFocused();
  expect(problems).toEqual([]);
});

test('URL の引数はほかの見方と同じ: 済みの課題を選んで開くと、済みも出す', async ({ page }) => {
  const problems = collectProblems(page);
  await openReady(page, '/weave?issue=local-5');
  await expect(body(page)).toHaveAttribute('data-issue', 'local-5');
  await expect(body(page)).toHaveAttribute('data-issues', '16');
  await expect(page).toHaveURL(/\/weave\?issue=local-5&done=1$/);
  expect(problems).toEqual([]);
});

test('上の帯で見方を移っても、URL の引数をそのままにする（Issue link table → Start order → Issue link table）', async ({ page }) => {
  const problems = collectProblems(page);
  await openReady(page, '/weave?issue=local-9&done=1');
  await expect(page.locator('#band .view.current')).toHaveText('Issue link table');
  await page.locator('#band a.view', { hasText: 'Start order' }).click();
  await expect(page).toHaveURL(/\/order\?issue=local-9&done=1$/);
  await expect(body(page)).toHaveAttribute('data-state', 'ready');
  await expect(body(page)).toHaveAttribute('data-view', 'order');
  await expect(body(page)).toHaveAttribute('data-issue', 'local-9');
  // egui の画面の上の帯は canvas の中なので、「Issue link table」の名の在る所を押す代わりに、同じ URL を開く。
  await page.goto('/weave?issue=local-9&done=1');
  await expect(body(page)).toHaveAttribute('data-state', 'ready');
  await expect(body(page)).toHaveAttribute('data-view', 'weave');
  await expect(body(page)).toHaveAttribute('data-issue', 'local-9');
  await expect(page.locator('#band a.view', { hasText: 'Issue links' })).toHaveAttribute('href', '/?issue=local-9&done=1');
  expect(problems).toEqual([]);
});

test('対の課題は糸の名に正本の札（新しいタブで開く link）を出し、子の名は字下げし、右の板に子の数と知らせを出す', async ({ page }) => {
  const problems = collectProblems(page);
  await openReady(page, '/weave');
  await expect(body(page)).toHaveAttribute('data-board', 'ready');
  const pair = page.locator('#rows li[data-pick="local-13"] a.pair');
  await expect(pair).toHaveText('Jira EXAMPLE-4');
  await expect(pair).toHaveAttribute('href', 'https://example.atlassian.net/browse/EXAMPLE-4');
  await expect(pair).toHaveAttribute('target', '_blank');
  await expect(page.locator('#rows li[data-pick="local-16"] a.pair')).toHaveText('GitHub example/repo#3');
  // 子（local-15）は親の直後で、字下げする。親が済みで隠れた子（local-8）は下げない。
  await expect(body(page)).toHaveAttribute('data-rows', /,local-13,local-15,local-16$/);
  await expect(page.locator('#rows li[data-pick="local-15"]')).toHaveAttribute('data-depth', '1');
  await expect(page.locator('#rows li[data-pick="local-8"]')).not.toHaveAttribute('data-depth', /.*/);
  // 読めない対と、親が済んで開いた子は、橙の印。
  await expect(page.locator('#rows li[data-pick="local-16"]')).toHaveClass(/\bwarn\b/);
  await expect(page.locator('#rows li[data-pick="local-8"]')).toHaveClass(/\bwarn\b/);

  await page.locator('#rows li[data-pick="local-13"] .title').click();
  await expect(body(page)).toHaveAttribute('data-issue', 'local-13');
  await expect(page.locator('#detail')).toContainText('子 2 つのうち 1 つ済み');
  await expect(page.locator('#detail')).toContainText('外の状態: In Progress');
  await expect(page.locator('#detail')).toContainText('対の状態は外の課題から（ここでは替えない）');
  await expect(page.locator('#detail .pair-box a.pair')).toHaveAttribute('target', '_blank');

  await page.locator('#rows li[data-pick="local-16"] .title').click();
  await expect(page.locator('#detail .pair-box.warn')).toContainText('外の課題を読めない');
  await expect(page.locator('#detail')).toContainText('子はみな済み。外の課題を替える時');

  await page.locator('#rows li[data-pick="local-8"] .title').click();
  await expect(page.locator('#detail .parent-box.warn')).toContainText('親は済み。この課題は開いたまま');

  await page.locator('button[data-only="paired"]').click();
  await expect(body(page)).toHaveAttribute('data-rows', 'local-13,local-16');
  expect(problems).toEqual([]);
});
