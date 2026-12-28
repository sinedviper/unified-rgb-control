// Runs on GitHub after the build. Collects what belongs to a release:
// the installer, `latest.json` for the updater and the notes for people.
import {
  copyFileSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';

const [tag, repository] = process.argv.slice(2);
const version = tag.replace(/^v/, '');
const FROM = 'src-tauri/target/release/bundle/nsis';
const TO = 'release';

const built = readFileSync('src-tauri/Cargo.toml', 'utf8').match(
  /^version = "([^"]+)/m,
)[1];
const changelog = JSON.parse(readFileSync('src/changelog.json', 'utf8'));
if (built !== version || changelog[0].version !== version) {
  throw new Error(
    `The tag ${tag}, Cargo.toml (${built}) and the changelog differ.`,
  );
}
const installers = readdirSync(FROM).filter((name) =>
  name.endsWith('-setup.exe'),
);
if (installers.length !== 1)
  throw new Error(`Expected one installer: ${installers}`);

// GitHub would change the spaces of the original name.
const name = `unified-rgb-control-${version}-setup.exe`;
mkdirSync(TO, { recursive: true });
copyFileSync(`${FROM}/${installers[0]}`, `${TO}/${name}`);
const latest = {
  version,
  pub_date: new Date().toISOString(),
  // Installed versions are older and only know their own changes.
  notes: JSON.stringify(changelog.slice(0, 10)),
  platforms: {
    'windows-x86_64': {
      signature: readFileSync(`${FROM}/${installers[0]}.sig`, 'utf8'),
      url: `https://github.com/${repository}/releases/download/${tag}/${name}`,
    },
  },
};
writeFileSync(`${TO}/latest.json`, JSON.stringify(latest, null, 2));
writeFileSync(
  'release-notes.md',
  `${changelog[0].changes.en.map((change) => `- ${change}`).join('\n')}

Download \`${name}\` and run it. The app updates itself afterwards. Windows may
warn about an unknown publisher, because the installer has no paid certificate.
`,
);
