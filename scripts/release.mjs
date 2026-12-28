// Prepares a release: node scripts/release.mjs 0.3.0
// Sets the version, commits and tags. Pushing the tag builds and publishes it.
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';

const CARGO = 'src-tauri/Cargo.toml';
const LOCK = 'src-tauri/Cargo.lock';
const version = process.argv[2];
const git = (...args) => execFileSync('git', args, { encoding: 'utf8' }).trim();

function stop(reason) {
  console.error(reason);
  process.exit(1);
}

if (!/^\d+\.\d+\.\d+$/.test(version ?? '')) stop('Usage: 0.3.0');
if (git('status', '--porcelain')) stop('Commit your changes first.');
if (git('tag', '--list', `v${version}`)) stop(`v${version} exists already.`);
const [newest] = JSON.parse(readFileSync('src/changelog.json', 'utf8'));
if (newest.version !== version) {
  stop(`src/changelog.json has to start with version ${version}.`);
}

function setVersion(file, pattern) {
  const text = readFileSync(file, 'utf8');
  if (!pattern.test(text)) stop(`No version found in ${file}.`);
  writeFileSync(file, text.replace(pattern, `$1${version}`));
}
setVersion(CARGO, /^(version = ")[^"]+/m);
setVersion(LOCK, /(name = "unified-rgb-control"\r?\nversion = ")[^"]+/);

// The version can be right already.
if (git('status', '--porcelain')) {
  git('commit', '-m', `Release ${version}`, '--', CARGO, LOCK);
}
git('tag', '-a', `v${version}`, '-m', `Version ${version}`);
console.log(
  `Tagged v${version}. Publish it with: git push origin main v${version}`,
);
