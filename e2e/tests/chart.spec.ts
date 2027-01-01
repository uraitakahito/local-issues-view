// Issue links（/）を、本物の local-issues-view-server を相手に、local-issues の代わり（stub.mjs の作り物の課題 16 個。
// 済みは local-5・local-10・local-14、上げた印は local-4・local-2・local-7、対は local-13・local-16）を読ませて、本物のブラウザで開く。canvas は DOM を
// 持たないので、画面が `document.body` に書く `data-` の欄（crates/app/src/web.rs の write）を見る。
import { expect, test } from '@playwright/test';
import { body, collectProblems, openReady } from './helpers';

test('Issue links は /api/board を読み、済みを隠した課題 13 個と、上げた課題 3 つを出す（console の誤りは 0）', async ({ page }) => {
  const problems = collectProblems(page);
  await openReady(page);
  await expect(body(page)).toHaveAttribute('data-view', 'chart');
  await expect(body(page)).toHaveAttribute('data-board', 'ready');
  await expect(body(page)).toHaveAttribute('data-issues', '13');
  // Start order の欄は、Issue links では空。
  await expect(body(page)).toHaveAttribute('data-order', '');
  await expect(body(page)).toHaveAttribute('data-raised', '3');
  await expect(body(page)).toHaveAttribute('data-issue', '');
  // 光る物を描く shader が WebGL2 で動いた（動かなければ、wgpu が console に誤りを出す）。
  expect(problems).toEqual([]);
});

test('URL の引数で、済みも出し（done=1）、課題を選ぶ（issue=local-2）', async ({ page }) => {
  const problems = collectProblems(page);
  await openReady(page, '/?done=1&issue=local-2');
  await expect(body(page)).toHaveAttribute('data-board', 'ready');
  await expect(body(page)).toHaveAttribute('data-issues', '16');
  await expect(body(page)).toHaveAttribute('data-raised', '3');
  await expect(body(page)).toHaveAttribute('data-issue', 'local-2');
  expect(problems).toEqual([]);
});

test('絞り（only）で、上げた 3 つ・待ち 4 つ（状態が待ちか、待ちの長さが在る）・外の課題 8 つ・対 2 つに絞る', async ({ page }) => {
  const problems = collectProblems(page);
  for (const [only, issues] of [['raised', '3'], ['waiting', '4'], ['outside', '8'], ['paired', '2']]) {
    await openReady(page, `/?only=${only}`);
    await expect(body(page)).toHaveAttribute('data-board', 'ready');
    await expect(body(page)).toHaveAttribute('data-issues', issues);
  }
  expect(problems).toEqual([]);
});
