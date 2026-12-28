import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { pathToFileURL } from 'node:url';

const project = 'SpaceWiz';

function run(directory, command, args, env = process.env) {
  const result = spawnSync(command, args, { cwd: directory, env, encoding: 'utf8' });
  if (result.error) throw result.error;
  return result;
}

function git(directory, ...args) {
  const result = run(directory, 'git', args, {
    ...process.env,
    GIT_AUTHOR_NAME: 'Bootstrap fixture',
    GIT_AUTHOR_EMAIL: 'bootstrap@example.test',
    GIT_COMMITTER_NAME: 'Bootstrap fixture',
    GIT_COMMITTER_EMAIL: 'bootstrap@example.test',
  });
  assert.equal(result.status, 0, result.stderr);
  return result.stdout.trim();
}

function fixture(t, { name = project, useAlternateCase = false } = {}) {
  const tempRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'corewiz-bootstrap-'));
  t.after(() => fs.rmSync(tempRoot, { recursive: true, force: true }));
  const alternateRoot = path.join(path.dirname(tempRoot), path.basename(tempRoot).toUpperCase());
  // On a case-insensitive Windows volume, Git can return the on-disk case.
  const root = useAlternateCase && process.platform === 'win32' && fs.existsSync(alternateRoot)
    ? alternateRoot
    : tempRoot;
  const upstream = path.join(root, 'upstream');
  const workspace = path.join(root, 'workspace');
  fs.mkdirSync(upstream);
  fs.mkdirSync(path.join(workspace, 'scripts'), { recursive: true });
  for (const relative of ['repositories.json', 'scripts/bootstrap.mjs']) {
    fs.copyFileSync(new URL('../' + relative, import.meta.url), path.join(workspace, relative));
  }

  git(upstream, 'init', '--initial-branch=dev');
  fs.writeFileSync(path.join(upstream, 'initial.txt'), 'initial\n');
  git(upstream, 'add', '.');
  git(upstream, 'commit', '-m', 'Initial fixture');
  git(upstream, 'branch', 'main');
  const env = {
    ...process.env,
    GIT_CONFIG_COUNT: '1',
    GIT_CONFIG_KEY_0: `url.${pathToFileURL(upstream).href}.insteadOf`,
    GIT_CONFIG_VALUE_0: `https://github.com/BatchRouter/${name}.git`,
  };

  function bootstrap(args = [name], expectedStatus = 0) {
    // Bootstrap must resolve the workspace from its own script, not the current directory.
    const result = run(root, process.execPath, [path.join(workspace, 'scripts/bootstrap.mjs'), ...args], env);
    assert.equal(result.status, expectedStatus, result.stdout + result.stderr);
    return result.stdout + result.stderr;
  }

  function commitFile(directory, name, contents) {
    fs.writeFileSync(path.join(directory, name), contents);
    git(directory, 'add', '--', name);
    git(directory, 'commit', '-m', `Add ${name}`);
    return git(directory, 'rev-parse', 'HEAD');
  }

  const projects = path.join(workspace, 'projects');
  return { bootstrap, commitFile, projects, checkout: path.join(projects, name), upstream };
}

for (const name of ['TaskWiz', 'TermWiz', 'NoteWiz', 'ContextWiz']) {
  test(`clones ${name} as an independent project on dev`, (t) => {
    const { bootstrap, checkout } = fixture(t, { name });
    assert.ok(bootstrap([name.toLowerCase()]).includes(`${name}: cloned dev`));
    assert.equal(git(checkout, 'branch', '--show-current'), 'dev');
    assert.equal(git(checkout, 'remote', 'get-url', 'origin'), `https://github.com/BatchRouter/${name}.git`);
  });
}

test('clones dev, leaves existing clones alone by default, then fast-forwards on request', (t) => {
  const { bootstrap, commitFile, checkout, upstream } = fixture(t, { useAlternateCase: true });
  assert.match(bootstrap(), /cloned dev/);
  assert.equal(git(checkout, 'branch', '--show-current'), 'dev');
  const before = git(checkout, 'rev-parse', 'HEAD');
  const after = commitFile(upstream, 'later.txt', 'new upstream contents\n');
  assert.match(bootstrap(), /already checked out/);
  assert.equal(git(checkout, 'rev-parse', 'HEAD'), before);
  assert.match(bootstrap(['spacewiz', '--update']), /fast-forwarded 1 commit/);
  assert.equal(git(checkout, 'rev-parse', 'HEAD'), after);
  assert.match(bootstrap(['--update', project]), /up to date/);
});

test('preserves local changes, branches, detached HEAD and divergent commits', (t) => {
  const { bootstrap, commitFile, checkout, upstream } = fixture(t);
  bootstrap();
  const update = [project, '--update'];
  const dirtyFile = path.join(checkout, 'initial.txt');
  fs.writeFileSync(dirtyFile, 'local edits\n');
  commitFile(upstream, 'remote.txt', 'remote\n');
  assert.match(bootstrap(update), /local changes/);
  assert.equal(fs.readFileSync(dirtyFile, 'utf8'), 'local edits\n');
  git(checkout, 'restore', 'initial.txt');

  git(checkout, 'switch', '-c', 'work');
  assert.match(bootstrap(update), /working on work/);
  git(checkout, 'switch', '--detach');
  assert.match(bootstrap(update), /detached HEAD/);
  git(checkout, 'switch', 'dev');
  const local = commitFile(checkout, 'local.txt', 'local\n');
  assert.match(bootstrap(update), /branch diverged/);
  assert.equal(git(checkout, 'rev-parse', 'HEAD'), local);
});

test('preserves ignored data when an upstream change would replace it', (t) => {
  const { bootstrap, commitFile, checkout, upstream } = fixture(t);
  commitFile(upstream, '.gitignore', 'cache.txt\n');
  bootstrap();
  const cache = path.join(checkout, 'cache.txt');
  fs.writeFileSync(cache, 'local cache\n');
  fs.writeFileSync(path.join(upstream, 'cache.txt'), 'upstream\n');
  git(upstream, 'add', '-f', 'cache.txt');
  git(upstream, 'commit', '-m', 'Add tracked cache');
  const head = git(checkout, 'rev-parse', 'HEAD');
  assert.match(bootstrap([project, '--update'], 1), /would be overwritten/);
  assert.equal(fs.readFileSync(cache, 'utf8'), 'local cache\n');
  assert.equal(git(checkout, 'rev-parse', 'HEAD'), head);
});

test('rejects unknown project names and an existing checkout with the wrong origin', (t) => {
  const { bootstrap, checkout, projects } = fixture(t);
  assert.match(bootstrap(['../SpaceWiz'], 1), /Unknown project/);
  assert.equal(fs.existsSync(projects), false);
  bootstrap();
  git(checkout, 'remote', 'set-url', 'origin', 'https://github.com/Other/SpaceWiz.git');
  const before = git(checkout, 'rev-parse', 'HEAD');
  assert.match(bootstrap([project, '--update'], 1), /Expected origin to point to BatchRouter\/SpaceWiz/);
  assert.equal(git(checkout, 'rev-parse', 'HEAD'), before);
  assert.equal(git(checkout, 'remote', 'get-url', 'origin'), 'https://github.com/Other/SpaceWiz.git');
});

test('preserves ordinary directories and refuses linked project directories', (t) => {
  const { bootstrap, checkout, upstream } = fixture(t);
  fs.mkdirSync(checkout, { recursive: true });
  const unrelated = path.join(checkout, 'data.txt');
  fs.writeFileSync(unrelated, 'keep this\n');
  assert.match(bootstrap([project], 1), /not a git repository|different Git checkout/i);
  assert.equal(fs.readFileSync(unrelated, 'utf8'), 'keep this\n');

  fs.renameSync(checkout, checkout + '-backup');
  fs.symlinkSync(upstream, checkout, process.platform === 'win32' ? 'junction' : 'dir');
  assert.match(bootstrap([project], 1), /Expected a real directory/);
  assert.equal(fs.readFileSync(path.join(upstream, 'initial.txt'), 'utf8'), 'initial\n');
});
