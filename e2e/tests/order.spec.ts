// Start order（/order）を、本物の local-issues-view-server を相手に、local-issues の代わり（stub.mjs の作り物の課題 16 個。
// 済みは local-5・local-10・local-14、待ちの長さが在るのは local-2・local-3・local-6・local-9、local-13 の子は local-14・
// local-15）を読ませて、本物のブラウザで開く。
// canvas は DOM を持たないので、画面が `document.body` に書く `data-` の欄（crates/app/src/web.rs の write）を見る。
import { expect, test } from '@playwright/test';
import { body, collectProblems, openReady } from './helpers';

type Issue = { key: string; status: string; expectedWait?: unknown };

test('札は /api/board の並びのまま（済みを隠す）で、待ちの帯は待ちの長さが在る課題だけ（WebGL2 で描き、console の誤りは 0）', async ({ page, request }) => {
  const problems = collectProblems(page);
  const board = await (await request.get('/api/board')).json();
  const open: Issue[] = board.issues.filter((issue: Issue) => issue.status !== 'done');
  await openReady(page, '/order');
  await expect(body(page)).toHaveAttribute('data-view', 'order');
  await expect(body(page)).toHaveAttribute('data-board', 'ready');
  await expect(body(page)).toHaveAttribute('data-issues', String(open.length));
  await expect(body(page)).toHaveAttribute('data-order', open.map((issue) => issue.key).join(','));
  await expect(body(page)).toHaveAttribute(
    'data-bars',
    open.filter((issue) => issue.expectedWait).map((issue) => issue.key).join(','),
  );
  // 作り物の課題: 頭は上げた 3 つ。帯は 4 つで、待ちの長さの無い課題（local-4 など）には出さない。
  await expect(body(page)).toHaveAttribute('data-order', /^local-4,local-2,local-7,/);
  await expect(body(page)).toHaveAttribute('data-bars', 'local-2,local-3,local-6,local-9');
  // 子は親の直後（済みの local-14 は隠す）。
  await expect(body(page)).toHaveAttribute('data-order', /,local-13,local-15,local-16$/);
  const contexts = await page.locator('canvas#screen').evaluate((canvas: HTMLCanvasElement) => ({
    webgl2: canvas.getContext('webgl2') !== null,
    webgpu: canvas.getContext('webgpu') !== null,
  }));
  expect(contexts).toEqual({ webgl2: true, webgpu: false });
  expect(problems).toEqual([]);
});

test('URL の引数は Issue links と同じ: 済みも出し（done=1）、課題を選ぶ（issue=local-9）', async ({ page, request }) => {
  const problems = collectProblems(page);
  const board = await (await request.get('/api/board')).json();
  await openReady(page, '/order?done=1&issue=local-9');
  await expect(body(page)).toHaveAttribute('data-view', 'order');
  await expect(body(page)).toHaveAttribute('data-issues', '16');
  await expect(body(page)).toHaveAttribute('data-order', board.issues.map((issue: Issue) => issue.key).join(','));
  await expect(body(page)).toHaveAttribute('data-issue', 'local-9');
  expect(problems).toEqual([]);
});
