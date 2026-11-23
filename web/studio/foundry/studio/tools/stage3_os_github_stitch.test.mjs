import assert from 'node:assert/strict';
import crypto from 'node:crypto';
import { createServer } from 'node:http';
import { test } from 'node:test';
import { createGitHubVault, validateGitHubApiBase } from '../shell/github-vault.mjs';
import { createGitHubClient, parseGitHubRepoSpec } from '../shell/github-client.mjs';
import { StitchSignalSession, createStitchNetwork } from '../shell/stitch-network.mjs';

function makeChaChaCore() {
  return {
    seal(key, plaintext) {
      const iv = crypto.randomBytes(12);
      const cipher = crypto.createCipheriv('chacha20-poly1305', key, iv, { authTagLength: 16 });
      const ct = Buffer.concat([cipher.update(plaintext), cipher.final()]);
      const tag = cipher.getAuthTag();
      return new Uint8Array(Buffer.concat([iv, ct, tag]));
    },
    open(key, sealed) {
      const buf = Buffer.from(sealed);
      const iv = buf.subarray(0, 12);
      const tag = buf.subarray(buf.length - 16);
      const ct = buf.subarray(12, buf.length - 16);
      const decipher = crypto.createDecipheriv('chacha20-poly1305', key, iv, { authTagLength: 16 });
      decipher.setAuthTag(tag);
      return new Uint8Array(Buffer.concat([decipher.update(ct), decipher.final()]));
    },
  };
}

function startMockGitHub() {
  const refs = new Map();
  let nextId = 1;
  const sha = (s) => crypto.createHash('sha1').update(s).digest('hex');

  const blobs = new Map();
  const trees = new Map();
  const commits = new Map();
  const repos = new Map();

  function initRepo(owner, repo, initialFiles) {
    const entries = [];
    for (const [path, content] of Object.entries(initialFiles)) {
      const bSha = sha(`blob:${nextId++}:${path}:${content}`);
      blobs.set(bSha, { sha: bSha, content: Buffer.from(content, 'utf8').toString('base64'), encoding: 'base64' });
      entries.push({ path, mode: '100644', type: 'blob', sha: bSha, size: Buffer.byteLength(content, 'utf8') });
    }
    const tSha = sha(`tree:${nextId++}`);
    trees.set(tSha, entries);
    const cSha = sha(`commit:${nextId++}`);
    commits.set(cSha, { sha: cSha, tree: { sha: tSha }, message: 'Initial commit', parents: [] });
    refs.set(`${owner}/${repo}:heads/main`, cSha);
    repos.set(`${owner}/${repo}`, {
      name: repo,
      full_name: `${owner}/${repo}`,
      private: false,
      default_branch: 'main',
      html_url: `https://github.com/${owner}/${repo}`,
      owner: { login: owner },
    });
    return cSha;
  }

  initRepo('octocat', 'hello-uor', {
    'README.md': '# Hello UOR\n',
    'src/main.ts': 'export const greeting = "hello v1";\n',
  });

  const server = createServer(async (req, res) => {
    const url = new URL(req.url, 'http://127.0.0.1');
    const chunks = [];
    for await (const c of req) chunks.push(c);
    const rawBody = Buffer.concat(chunks).toString('utf8');
    const body = rawBody ? JSON.parse(rawBody) : null;

    const send = (code, data) => {
      res.writeHead(code, { 'content-type': 'application/json' });
      res.end(JSON.stringify(data));
    };

    if (req.headers.authorization !== 'Bearer ghp_unit_secret_token_12345') {
      return send(401, { message: 'Bad credentials' });
    }

    if (req.method === 'GET' && url.pathname === '/user') {
      return send(200, { login: 'octocat', name: 'The Octocat', avatar_url: 'https://example.invalid/a.png' });
    }
    if (req.method === 'GET' && url.pathname === '/user/repos') {
      return send(200, Array.from(repos.values()));
    }

    const repoMatch = url.pathname.match(/^\/repos\/([^/]+)\/([^/]+)(.*)$/);
    if (!repoMatch) return send(404, { message: 'Not Found' });
    const [, owner, repo, tail] = repoMatch;
    const key = `${owner}/${repo}`;

    if (req.method === 'GET' && tail === '') {
      const r = repos.get(key);
      return r ? send(200, r) : send(404, { message: 'Not Found' });
    }
    if (req.method === 'GET' && tail === '/branches') {
      const head = refs.get(`${key}:heads/main`);
      return send(200, [{ name: 'main', commit: { sha: head } }]);
    }
    if (req.method === 'GET' && tail === '/git/ref/heads/main') {
      const head = refs.get(`${key}:heads/main`);
      return head ? send(200, { ref: 'refs/heads/main', object: { sha: head, type: 'commit' } }) : send(404, { message: 'Not Found' });
    }
    if (req.method === 'PATCH' && tail === '/git/refs/heads/main') {
      if (body?.force !== false) return send(400, { message: 'CAS push requires force: false' });
      refs.set(`${key}:heads/main`, body.sha);
      return send(200, { ref: 'refs/heads/main', object: { sha: body.sha, type: 'commit' } });
    }
    let m;
    if (req.method === 'GET' && (m = tail.match(/^\/git\/commits\/([0-9a-f]+)$/))) {
      const c = commits.get(m[1]);
      return c ? send(200, c) : send(404, { message: 'Not Found' });
    }
    if (req.method === 'GET' && (m = tail.match(/^\/git\/trees\/([0-9a-f]+)$/))) {
      const t = trees.get(m[1]);
      return t ? send(200, { sha: m[1], tree: t }) : send(404, { message: 'Not Found' });
    }
    if (req.method === 'GET' && (m = tail.match(/^\/git\/blobs\/([0-9a-f]+)$/))) {
      const b = blobs.get(m[1]);
      return b ? send(200, b) : send(404, { message: 'Not Found' });
    }
    if (req.method === 'POST' && tail === '/git/blobs') {
      const bSha = sha(`blob:${nextId++}:${body.content}`);
      blobs.set(bSha, { sha: bSha, content: body.content, encoding: body.encoding || 'base64' });
      return send(201, { sha: bSha });
    }
    if (req.method === 'POST' && tail === '/git/trees') {
      const baseEntries = new Map((trees.get(body.base_tree) || []).map((e) => [e.path, e]));
      for (const item of body.tree || []) {
        if (item.sha === null) baseEntries.delete(item.path);
        else baseEntries.set(item.path, { path: item.path, mode: '100644', type: 'blob', sha: item.sha });
      }
      const tSha = sha(`tree:${nextId++}`);
      trees.set(tSha, Array.from(baseEntries.values()));
      return send(201, { sha: tSha });
    }
    if (req.method === 'POST' && tail === '/git/commits') {
      const cSha = sha(`commit:${nextId++}:${body.message}`);
      commits.set(cSha, { sha: cSha, tree: { sha: body.tree }, message: body.message, parents: (body.parents || []).map((p) => ({ sha: p })) });
      return send(201, { sha: cSha });
    }
    return send(404, { message: `Unhandled ${req.method} ${url.pathname}` });
  });

  return new Promise((resolve) => {
    server.listen(0, '127.0.0.1', () => {
      const addr = server.address();
      resolve({
        baseUrl: `http://127.0.0.1:${addr.port}`,
        advanceRemote(owner, repo, branch, path, content) {
          const curHead = refs.get(`${owner}/${repo}:heads/${branch}`);
          const parentCommit = commits.get(curHead);
          const baseEntries = new Map((trees.get(parentCommit.tree.sha) || []).map((e) => [e.path, e]));
          const bSha = sha(`blob:${nextId++}:${content}`);
          blobs.set(bSha, { sha: bSha, content: Buffer.from(content, 'utf8').toString('base64'), encoding: 'base64' });
          baseEntries.set(path, { path, mode: '100644', type: 'blob', sha: bSha });
          const tSha = sha(`tree:${nextId++}`);
          trees.set(tSha, Array.from(baseEntries.values()));
          const cSha = sha(`commit:${nextId++}:remote`);
          commits.set(cSha, { sha: cSha, tree: { sha: tSha }, message: 'Remote advance', parents: [{ sha: curHead }] });
          refs.set(`${owner}/${repo}:heads/${branch}`, cSha);
          return cSha;
        },
        close: () => new Promise((done) => server.close(done)),
      });
    });
  });
}

test('github-vault seals PAT with ChaCha20-Poly1305 and never leaks token in public status', async () => {
  const refs = new Map();
  const key = crypto.randomBytes(32);
  const core = makeChaChaCore();
  const vault = createGitHubVault({
    coreReady: Promise.resolve(core),
    deriveVaultKey: async () => key,
    getRef: async (k) => refs.get(k),
    putRef: async (k, v) => { refs.set(k, v); },
    deleteRef: async (k) => { refs.delete(k); },
  });

  const secret = 'ghp_unit_secret_token_12345';
  const pub = await vault.saveCredentials({ token: secret, login: 'octocat', apiBase: 'http://127.0.0.1:9999' });
  assert.equal(pub.connected, true);
  assert.equal(pub.login, 'octocat');
  assert.equal('token' in pub, false);
  const rawStored = refs.get('vault:github:credentials');
  assert.ok(rawStored.sealedToken instanceof Uint8Array);
  assert.equal(JSON.stringify(rawStored).includes(secret), false);

  const opened = await vault.readCredentials();
  assert.equal(opened.token, secret);

  assert.throws(() => validateGitHubApiBase('http://evil.example.com'), /https/i);
  await vault.clear();
  assert.equal((await vault.getPublicStatus()).connected, false);
});

test('github-client performs clone, diff, CAS push (force:false), conflict refusal, and pull', async () => {
  const mock = await startMockGitHub();
  try {
    assert.deepEqual(parseGitHubRepoSpec({ url: 'https://github.com/octocat/hello-uor.git' }), { owner: 'octocat', repo: 'hello-uor' });
    const refs = new Map();
    const apps = new Map();
    const files = new Map();
    let appSeq = 0;

    const vault = createGitHubVault({
      coreReady: Promise.resolve(makeChaChaCore()),
      deriveVaultKey: async () => crypto.randomBytes(32),
      getRef: async (k) => refs.get(k),
      putRef: async (k, v) => { refs.set(k, v); },
      deleteRef: async (k) => { refs.delete(k); },
    });
    const client = createGitHubClient({
      vault,
      getApp: async (id) => apps.get(id),
      listApps: async () => Array.from(apps.values()),
      putApp: async (id, app) => { apps.set(id, app); },
      listAppFiles: async (id) =>
        Array.from(files.keys())
          .filter((k) => k.startsWith(`${id}:`))
          .map((k) => k.slice(`${id}:`.length))
          .sort(),
      readAppFile: async (id, p) => files.get(`${id}:${p}`),
      getRef: async (k) => refs.get(k),
      putRef: async (k, v) => { refs.set(k, v); },
      deleteRef: async (k) => { refs.delete(k); },
      createClonedProject: async ({ name, files: initial, appDefaults }) => {
        const id = ++appSeq;
        const app = { id, name, path: name, ...appDefaults };
        apps.set(id, app);
        for (const [p, content] of Object.entries(initial)) {
          files.set(`${id}:${p}`, content);
        }
        return { app, chatId: id };
      },
      applyWorkspacePatch: async (id, patch) => {
        for (const w of patch.writes || []) files.set(`${id}:${w.path}`, w.content);
        for (const d of patch.deletes || []) files.delete(`${id}:${d}`);
      },
    });

    const connected = await client.connect({ token: 'ghp_unit_secret_token_12345', apiBase: mock.baseUrl });
    assert.equal(connected.login, 'octocat');

    const cloned = await client.cloneRepoFromUrl({ url: 'octocat/hello-uor' });
    assert.equal(cloned.ok, true);
    assert.equal(cloned.fileCount, 2);
    assert.equal(files.get(`${cloned.app.id}:src/main.ts`), 'export const greeting = "hello v1";\n');

    files.set(`${cloned.app.id}:src/main.ts`, 'export const greeting = "hello v2";\n');
    const d = await client.diff({ appId: cloned.app.id });
    assert.deepEqual(d.modified, ['src/main.ts']);

    const pushed = await client.push({ appId: cloned.app.id, message: 'Update greeting' });
    assert.equal(pushed.ok, true);
    assert.equal(pushed.filesPushed, 1);

    mock.advanceRemote('octocat', 'hello-uor', 'main', 'REMOTE.md', 'from remote\n');
    const stale = await client.push({ appId: cloned.app.id, message: 'Stale' });
    assert.equal(stale.ok, false);
    assert.equal(stale.conflict, true);

    const pulled = await client.pull({ appId: cloned.app.id });
    assert.equal(pulled.ok, true);
    assert.equal(files.get(`${cloned.app.id}:REMOTE.md`), 'from remote\n');
  } finally {
    await mock.close();
  }
});

test('stitch-network validates Ed25519 stitch.signal/1 envelopes, rejects replay, and fetches local resources', async () => {
  const alice = new StitchSignalSession('uor-test-room');
  const bob = new StitchSignalSession('uor-test-room');

  const announce = await alice.sign({ kind: 'announce' });
  const verified1 = await bob.verify(announce);
  assert.ok(verified1);
  assert.equal(verified1.profile, 'stitch.signal/1');

  // Replay of same sequence must be rejected.
  assert.equal(await bob.verify(announce), null);

  // Tampered payload must fail signature verification.
  const tampered = structuredClone(await alice.sign({ kind: 'hello', to: (await bob.identity()).id, targetSession: bob.session }));
  tampered.sequence += 1;
  assert.equal(await bob.verify(tampered), null);

  const net = createStitchNetwork({
    resolveLocalResource: async (path) => ({ ok: path === 'app.json', status: path === 'app.json' ? 200 : 404, body_preview: '{"name":"UOR-R4"}' }),
  });
  const localRes = await net.fetchPeer('stitch://local/app.json');
  assert.equal(localRes.ok, true);
  assert.ok(localRes.body_preview.includes('UOR-R4'));
  const offlineRes = await net.fetchPeer('stitch://key-nonexistent/app.json');
  assert.equal(offlineRes.ok, false);
  await net.disconnect();
});
