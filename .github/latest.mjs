// Firma los dos instaladores de <carpeta> y deja ahí el latest.json que lee la app (RF-85).
// Uso: node .github/latest.mjs <carpeta> [llave-publica]. Sin la segunda, usa la de tauri.conf.json.
// La llave privada llega en TAURI_SIGNING_PRIVATE_KEY y TAURI_SIGNING_PRIVATE_KEY_PASSWORD.
import { execFileSync } from "node:child_process";
import { createHash, createPublicKey, verify } from "node:crypto";
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const raiz = fileURLToPath(new URL("..", import.meta.url));
const leer = (ruta) => readFileSync(join(raiz, ruta), "utf8");
const exigir = (bien, mensaje) => {
  if (bien) return;
  console.error(`::error::${mensaje}`);
  process.exit(1);
};

const [carpeta, archivoPublica] = process.argv.slice(2);
exigir(carpeta, "Falta la carpeta de los instaladores.");
exigir(process.env.TAURI_SIGNING_PRIVATE_KEY, "Falta el secreto TAURI_SIGNING_PRIVATE_KEY (docs/guias/publicar-una-version.md).");

const version = leer("Cargo.toml").match(/^version = "(.+)"/m)[1];
const notes = leer(`docs/versiones/v${version}.md`);
const publica = archivoPublica
  ? readFileSync(archivoPublica, "utf8").trim()
  : JSON.parse(leer("app/src-tauri/tauri.conf.json")).plugins?.updater?.pubkey;
exigir(publica, "plugins.updater.pubkey está vacía en app/src-tauri/tauri.conf.json: nadie podría actualizarse.");

// Las llaves y firmas de Tauri son archivos de minisign en base64: algoritmo (2), id de la llave (8) y datos.
const lineas = (base64) => Buffer.from(base64, "base64").toString("utf8").split(/\r?\n/);
const llave = Buffer.from(lineas(publica)[1] ?? "", "base64");
exigir(llave.length === 42, "plugins.updater.pubkey no es una llave pública de Tauri.");
const ed25519 = createPublicKey({ format: "jwk", key: { kty: "OKP", crv: "Ed25519", x: llave.subarray(10).toString("base64url") } });

// Lo mismo que comprobará la app: llave, archivo y número de versión.
function comprobar(archivo, firma) {
  const [, cuerpo, comentario, global] = lineas(firma);
  const datos = Buffer.from(cuerpo, "base64");
  exigir(datos.subarray(2, 10).equals(llave.subarray(2, 10)), "La llave privada no es pareja de plugins.updater.pubkey.");
  const contenido = readFileSync(archivo);
  const mensaje = datos.toString("latin1", 0, 2) === "ED" ? createHash("blake2b512").update(contenido).digest() : contenido;
  const firmado = datos.subarray(10);
  const texto = comentario.replace("trusted comment: ", "");
  exigir(
    verify(null, mensaje, ed25519, firmado) &&
      verify(null, Buffer.concat([firmado, Buffer.from(texto)]), ed25519, Buffer.from(global, "base64")),
    `La firma de ${archivo} no es válida.`,
  );
  exigir(texto.split("\t").includes(`version:${version}`), `La firma de ${archivo} no lleva la versión ${version}.`);
}

const platforms = {};
for (const [plataforma, nombre] of [
  ["windows-x86_64-nsis", `Malacate_${version}_x64-setup.exe`],
  ["linux-x86_64-deb", `Malacate_${version}_amd64.deb`],
]) {
  const archivo = join(carpeta, nombre);
  try {
    const cli = join(raiz, "app/node_modules/@tauri-apps/cli/tauri.js");
    execFileSync(process.execPath, [cli, "signer", "sign", "--app-version", version, archivo], {
      stdio: ["ignore", "ignore", "inherit"],
    });
  } catch {
    exigir(false, `No se pudo firmar ${nombre}: revisa que exista y que la contraseña sea la de la llave.`);
  }
  const signature = readFileSync(`${archivo}.sig`, "utf8").trim();
  rmSync(`${archivo}.sig`);
  comprobar(archivo, signature);
  const url = `https://github.com/MiguelRumbo/Malacate-AI/releases/download/v${version}/${nombre}`;
  platforms[plataforma] = { signature, url };
}

writeFileSync(join(carpeta, "latest.json"), JSON.stringify({ version, notes, pub_date: new Date().toISOString(), platforms }, null, 2));
console.log(`latest.json de la ${version} listo.`);
