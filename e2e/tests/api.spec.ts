// 画面が読む道（/api/board）を、本物の local-issues-view-server を相手に、local-issues の代わり（stub.mjs）を読ませて見る。
import { expect, test } from '@playwright/test';

test('/api/board は、代わりの課題 16 個を一覧の並びで返す（上げた印のある課題が、上げた時刻の新しい順に頭）', async ({ request }) => {
  const response = await request.get('/api/board');
  expect(response.status()).toBe(200);
  const board = await response.json();
  const keys = board.issues.map((issue: { key: string }) => issue.key);
  expect(keys).toHaveLength(16);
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

type Issue = {
  key: string;
  parent?: string;
  children?: number;
  childrenDone?: number;
  counterpart?: { key: string; tool?: string; url?: string; state?: string; copiedAt?: number; lostAt?: number };
};

test('/api/board は、対の外の課題と親と子の数を返し、子を親の直後に寄せる（ほかは番号の順のまま）', async ({ request }) => {
  const board = await (await request.get('/api/board')).json();
  const issues: Issue[] = board.issues;
  expect(issues.map((issue) => issue.key)).toEqual([
    'local-4', 'local-2', 'local-7',
    'local-1', 'local-3', 'local-5', 'local-8', 'local-6', 'local-9', 'local-11', 'local-12',
    'local-13', 'local-14', 'local-15', 'local-16', 'local-10',
  ]);
  const at = (key: string) => issues.find((issue) => issue.key === key) as Issue;
  const jira = at('local-13');
  expect(jira.counterpart).toMatchObject({
    key: 'EXAMPLE-4', tool: 'jira', url: 'https://example.atlassian.net/browse/EXAMPLE-4', state: 'In Progress',
  });
  expect(typeof jira.counterpart?.copiedAt).toBe('number');
  expect(jira.counterpart?.lostAt).toBeUndefined();
  expect([jira.children, jira.childrenDone]).toEqual([2, 1]);
  expect(at('local-14').parent).toBe('local-13');
  // 読めない対（子はみな済み）。
  const github = at('local-16');
  expect(github.counterpart).toMatchObject({ key: 'example/repo#3', tool: 'github' });
  expect(typeof github.counterpart?.lostAt).toBe('number');
  expect([github.children, github.childrenDone]).toEqual([1, 1]);
  // 対でも親でもない課題には、欄ごと無い。
  expect(Object.keys(at('local-12'))).not.toContain('counterpart');
  expect(Object.keys(at('local-12'))).not.toContain('parent');
  expect(Object.keys(at('local-12'))).not.toContain('children');
});
