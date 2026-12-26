// 入口（/）を、本物の local-issues-view-server を相手に、本物のブラウザで開く。画面は canvas 1 枚（egui）で DOM を持たないので、
// 見るのは `document.body` の `data-` の欄と、題と、console。
import { expect, test } from '@playwright/test';
import { body, collectProblems, openReady } from './helpers';

test('入口を開くと、画面が WebGL2 で起き、題が出る（console の誤りと CSP の違反は 0）', async ({ page }) => {
  const problems = collectProblems(page);
  await openReady(page);
  await expect(page).toHaveTitle('local-issues-view');
  await expect(page.locator('canvas#screen')).toBeVisible();
  // ブラウザの言葉（playwright.config.ts の locale は ja-JP）で起きる。
  await expect(body(page)).toHaveAttribute('data-lang', 'ja');
  // 描くのは WebGL2 だけ（crates/app/src/web.rs）。getContext は、canvas が持つ種類の名なら持っている物を返し、
  // ほかの種類の名なら null を返す。
  const contexts = await page.locator('canvas#screen').evaluate((canvas: HTMLCanvasElement) => ({
    webgl2: canvas.getContext('webgl2') !== null,
    webgpu: canvas.getContext('webgpu') !== null,
  }));
  expect(contexts).toEqual({ webgl2: true, webgpu: false });
  expect(problems).toEqual([]);
});
