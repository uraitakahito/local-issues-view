// 画面が読む道（/api/board）を、本物の local-issues-view-server を相手に、local-issues の代わり（stub.mjs）を読ませて見る。
import { expect, test } from '@playwright/test';

test('/api/board は、代わりの課題 12 個を一覧の並びのまま返す（上げた印のある課題が、上げた時刻の新しい順に頭）', async ({ request }) => {
  const response = await request.get('/api/board');
  expect(response.status()).toBe(200);
  const board = await response.json();
  const keys = board.issues.map((issue: { key: string }) => issue.key);
  expect(keys).toHaveLength(12);
  expect(keys.slice(0, 3)).toEqual(['local-4', 'local-2', 'local-7']);
  expect(board.issues.slice(0, 3).every((issue: { raised?: unknown }) => issue.raised)).toBe(true);
  expect(board.issues.slice(3).some((issue: { raised?: unknown }) => issue.raised)).toBe(false);
  // ローカルでない相手は、初めて出た順に 1 度ずつ。
  const peers = board.peers.map((peer: { target: string; kind: string }) => `${peer.kind}:${peer.target}`);
  expect(peers).toEqual([
    'external:EXAMPLE-2',
    'task:t-ab12',
    'external:example/repo#2',
    'external:EXAMPLE-1',
    'external:example/repo#1',
    'external:EXAMPLE-3',
  ]);
});
