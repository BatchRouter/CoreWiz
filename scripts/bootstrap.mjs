import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const workspace = fileURLToPath(new URL('../', import.meta.url));
const projectsDirectory = path.join(workspace, 'projects');
const { GIT_DIR, GIT_WORK_TREE, GIT_COMMON_DIR, GIT_INDEX_FILE, ...environment } = process.env;

function git(directory, args, { missing = false } = {}) {
  const result = spawnSync('git', ['-C', directory, ...args], {
    encoding: 'utf8',
    env: { ...environment, GIT_TERMINAL_PROMPT: '0' },
  });
  if (result.error) throw result.error;
  if (result.status === 1 && missing) return '';
  if (result.status !== 0) {
    throw new Error(result.stderr.trim() || `git ${args[0]} failed (${result.signal ?? result.status})`);
  }
  return result.stdout.trim();
}

function readManifest() {
  const manifest = JSON.parse(fs.readFileSync(path.join(workspace, 'repositories.json'), 'utf8'));
  // Preview repositories are available to developers before they have a
  // product site, shared navigation and published discovery metadata.
  if (Array.isArray(manifest.projects) && manifest.previewProjects !== undefined) {
    if (!Array.isArray(manifest.previewProjects)) throw new Error('Invalid previewProjects in repositories.json.');
    manifest.projects.push(...manifest.previewProjects);
  }
  const { workspace: repository, developmentBranch, stableBranch, projects } = manifest;
  if (repository !== 'BatchRouter/CoreWiz' || developmentBranch !== 'dev' || stableBranch !== 'main') {
    throw new Error('Expected the BatchRouter/CoreWiz workspace with dev and main branches.');
  }
  const names = new Set([repository.split('/')[1].toLowerCase()]);
  if (!Array.isArray(projects) || projects.length === 0) throw new Error('No projects in repositories.json.');
  for (const project of projects) {
    if (!/^[A-Za-z][A-Za-z0-9]*Wiz$/.test(project.name)
        || names.has(project.name.toLowerCase())
        || project.repository !== `BatchRouter/${project.name}`) {
      throw new Error(`Invalid or duplicate project in repositories.json (${project.name}).`);
    }
    names.add(project.name.toLowerCase());
  }
  return manifest;
}

function readArguments(args, projects) {
  const selected = new Set();
  let update = false;
  for (const arg of args) {
    if (arg === '--update') {
      update = true;
    } else {
      const match = projects.find(project => project.name.toLowerCase() === arg.toLowerCase());
      if (!match) throw new Error(`Unknown project or option (${arg}). Run with --help for usage.`);
      selected.add(match.name);
    }
  }
  return { update, selected: projects.filter(project => !selected.size || selected.has(project.name)) };
}

function requireDirectory(directory, info) {
  if (!info.isDirectory() || info.isSymbolicLink()) {
    throw new Error(`Expected a real directory at ${directory}.`);
  }
}

function githubRepository(url) {
  const match = /^(?:https:\/\/github\.com\/|git@github\.com:|ssh:\/\/git@github\.com\/)([a-z0-9-]+\/[a-z0-9-]+)(?:\.git)?\/?$/i.exec(url);
  return match?.[1].toLowerCase();
}

function verifyCheckout(directory, repository) {
  const root = git(directory, ['rev-parse', '--show-toplevel']);
  // Resolve the on-disk case when Git and the caller spell a Windows path differently.
  if (fs.realpathSync.native(root) !== fs.realpathSync.native(directory)) {
    throw new Error('Existing directory belongs to a different Git checkout.');
  }
  const origin = git(directory, ['config', '--local', '--get-all', 'remote.origin.url'], { missing: true });
  if (githubRepository(origin) !== repository.toLowerCase()) {
    throw new Error(`Expected origin to point to ${repository}.`);
  }
}

function skipUpdate(directory, branch, upstream) {
  if (git(directory, ['status', '--porcelain', '--untracked-files=all', '--ignore-submodules=none'])) {
    return 'local changes';
  }
  const currentBranch = git(directory, ['symbolic-ref', '--quiet', '--short', 'HEAD'], { missing: true });
  if (!currentBranch) return 'detached HEAD';
  if (currentBranch !== branch) return `working on ${currentBranch}`;
  const configuredUpstream = git(directory, ['for-each-ref', '--format=%(upstream)', `refs/heads/${branch}`]);
  if (configuredUpstream !== upstream) return `${branch} needs to track origin/${branch}`;
  // A conflict operation can be active even if it has no outstanding file changes.
  for (const state of ['MERGE_HEAD', 'CHERRY_PICK_HEAD', 'REVERT_HEAD', 'rebase-apply', 'rebase-merge', 'sequencer', 'BISECT_LOG']) {
    const gitPath = git(directory, ['rev-parse', '--git-path', state]);
    if (fs.existsSync(path.resolve(directory, gitPath))) return 'another Git operation is active';
  }
  return '';
}

function updateCheckout(directory, branch) {
  const upstream = `refs/remotes/origin/${branch}`;
  const before = skipUpdate(directory, branch, upstream);
  if (before) return `skipped (${before})`;
  git(directory, ['fetch', '--no-tags', '--no-recurse-submodules', 'origin', `refs/heads/${branch}:${upstream}`]);
  const after = skipUpdate(directory, branch, upstream);
  if (after) return `skipped (${after})`;

  const [ahead, behind] = git(directory, ['rev-list', '--left-right', '--count', `HEAD...${upstream}`])
    .split(/\s+/).map(Number);
  if (ahead) return behind ? 'skipped (branch diverged)' : 'skipped (local commits)';
  if (!behind) return 'up to date';

  git(directory, ['-c', 'merge.autostash=false', '-c', 'submodule.recurse=false', 'merge', '--ff-only', '--no-overwrite-ignore', upstream]);
  return `fast-forwarded ${behind} commit(s)`;
}

function bootstrap(project, branch, update) {
  const directory = path.join(projectsDirectory, project.name);
  const existing = fs.lstatSync(directory, { throwIfNoEntry: false });
  if (existing) {
    requireDirectory(directory, existing);
    verifyCheckout(directory, project.repository);
    return update ? updateCheckout(directory, branch) : 'already checked out';
  }
  git(projectsDirectory, [
    'clone', '--branch', branch, '--origin', 'origin', '--',
    `https://github.com/${project.repository}.git`, directory,
  ]);
  verifyCheckout(directory, project.repository);
  return `cloned ${branch}`;
}

function main(args) {
  if (args.includes('--help') || args.includes('-h')) {
    console.log('Usage: node scripts/bootstrap.mjs [--update] [Project ...]');
    console.log('Clone missing projects on dev. Pass --update to fast-forward eligible dev checkouts.');
    return;
  }
  const { developmentBranch, projects } = readManifest();
  const { selected, update } = readArguments(args, projects);
  fs.mkdirSync(projectsDirectory, { recursive: true });
  requireDirectory(projectsDirectory, fs.lstatSync(projectsDirectory));

  for (const project of selected) {
    try {
      console.log(`${project.name}: ${bootstrap(project, developmentBranch, update)}`);
    } catch (error) {
      console.error(`${project.name}: ${error.message}`);
      process.exitCode = 1;
    }
  }
}

try {
  main(process.argv.slice(2));
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
