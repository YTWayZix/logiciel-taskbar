// Change la version partout où elle est écrite : `npm run set-version -- 0.2.0`.
// Ensuite : commit, tag `v0.2.0`, push du tag ; la CI crée un brouillon de version.
// La mise à jour n'est proposée aux utilisateurs qu'une fois ce brouillon PUBLIÉ.
import { readFileSync, writeFileSync } from "node:fs";

const version = process.argv[2]?.replace(/^v/, "");
if (!version || !/^\d+\.\d+\.\d+$/.test(version)) {
  console.error("Usage : npm run set-version -- 1.2.3");
  process.exit(1);
}

const edit = (file, from, to) => {
  const text = readFileSync(file, "utf8");
  if (!from.test(text)) throw new Error(`Version introuvable dans ${file}`);
  writeFileSync(file, text.replace(from, to));
  console.log(`${file} → ${version}`);
};

edit("package.json", /("version":\s*")[^"]+(")/, `$1${version}$2`);
edit("src-tauri/tauri.conf.json", /("version":\s*")[^"]+(")/, `$1${version}$2`);
edit("src-tauri/Cargo.toml", /^(version\s*=\s*")[^"]+(")/m, `$1${version}$2`);
