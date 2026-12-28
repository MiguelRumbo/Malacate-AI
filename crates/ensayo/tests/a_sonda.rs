//! Temporal: qué puede importar OpenCode dentro del bloqueo de Windows.
#![cfg(windows)]
use aislamiento::ModuloAislamiento;
use contratos::aislamiento::*;
use nucleo::Base;
use std::path::PathBuf;
use std::process::Command;

const GUION: &str = r#"
const fs=require("fs"),path=require("path"),url=require("url");
const [suelto,casa]=[process.env.SUELTO,process.env.USERPROFILE];
const prueba=async(n,f)=>{try{console.log(n,"SÍ",String(await f()).slice(0,200))}catch(e){console.log(n,"NO",e?.code??"",String(e?.message??e).slice(0,300))}};
for(const d of [suelto,casa]){
  const p=path.join(d,"plug.js");
  await prueba("leer "+p,()=>fs.readFileSync(p,"utf8").length);
  await prueba("stat",()=>fs.statSync(p).size);
  await prueba("realpath",()=>fs.realpathSync.native(p));
  await prueba("realpath js",()=>fs.realpathSync(p));
  await prueba("import url",async()=>(await import(url.pathToFileURL(p).href)).a);
  await prueba("import ruta",async()=>(await import(p)).a);
  await prueba("require",()=>require(p).a);
  for(let x=d;;x=path.dirname(x)){await prueba("lista "+x,()=>fs.readdirSync(x).length);await prueba("  stat "+x,()=>fs.statSync(x).isDirectory());if(path.dirname(x)===x)break}
}
await prueba("data",async()=>(await import("data:text/javascript,export const a=1")).a);
await prueba("blob",async()=>(await import(URL.createObjectURL(new Blob(["export const a=1"],{type:"text/javascript"})))).a);
"#;

#[test]
#[ignore]
fn sonda() {
    let casa = std::env::home_dir().unwrap();
    let datos = tempfile::tempdir_in(&casa).unwrap();
    let base = Base::abrir(&datos.path().join("malacate.db")).unwrap();
    let ayudante = PathBuf::from(env!("CARGO_BIN_EXE_ensayo"));
    let modulo = ModuloAislamiento::abrir(base, datos.path(), &casa, ayudante).unwrap();
    modulo.cambiar(1, Restricciones { nivel: Some(Nivel::Cerrado), ..Default::default() }).unwrap();
    let paquetes = nucleo::buscar_programa("opencode").unwrap().parent().unwrap().join("node_modules/opencode-ai");
    let programa =
        [paquetes.join("node_modules/opencode-windows-arm64/bin/opencode.exe"), paquetes.join("bin/opencode.exe")]
            .into_iter()
            .find(|p| p.is_file())
            .unwrap();
    let suelto = nucleo::ruta_real(tempfile::tempdir().unwrap().keep().as_path()).unwrap();
    std::fs::write(suelto.join("plug.js"), "export const a = 1\n").unwrap();
    let proyecto = tempfile::tempdir().unwrap();
    for lista in ["", "1"] {
        let que = PorAbrir {
            proyecto: Some(1),
            quien: Quien::Comando,
            programa: programa.to_string_lossy().into_owned(),
            argumentos: vec!["-e".into(), GUION.replace('\n', " ")],
            carpeta: proyecto.path().into(),
            escribe: true,
            lecturas: vec![suelto.clone()],
            ayudantes: None,
            filtro: None,
            sesion_previa: None,
            entorno: vec![
                ("BUN_BE_BUN".into(), "1".into()),
                ("SUELTO".into(), suelto.clone().into()),
                ("MALACATE_SONDA".into(), lista.into()),
            ],
            servicios: Vec::new(),
        };
        let encerrado = modulo.encerrar(que).unwrap().unwrap();
        let suya = datos.path().join("encierros/1/comando/casa");
        std::fs::write(suya.join("plug.js"), "export const a = 1\n").unwrap();
        let mut orden = Command::new(&encerrado.programa);
        orden.args(&encerrado.argumentos).env_clear().envs(encerrado.entorno.iter().cloned());
        let s = orden.output().unwrap();
        println!("=== listar={lista:?}\n{}{}", String::from_utf8_lossy(&s.stdout), String::from_utf8_lossy(&s.stderr));
    }
}
