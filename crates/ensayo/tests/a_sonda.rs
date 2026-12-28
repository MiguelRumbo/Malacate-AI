//! Temporal: qué puede importar OpenCode dentro del bloqueo de Windows.
#![cfg(windows)]
use aislamiento::ModuloAislamiento;
use contratos::aislamiento::*;
use nucleo::Base;
use std::path::PathBuf;
use std::process::Command;

const GUION: &str = r#"
const fs=require("fs"),path=require("path"),url=require("url");
const prueba=async(n,f)=>{try{console.log(n,"SÍ",String(await f()).slice(0,200))}catch(e){console.log(n,"NO",e?.code??"",String(e?.message??e).slice(0,120))}};
for(const d of process.env.SUELTOS.split("|")){
  const p=path.join(d,"plug.js");
  console.log("== "+d);
  await prueba("  leer",()=>fs.readFileSync(p,"utf8").length);
  fs.mkdirSync(path.join(process.env.USERPROFILE,"x"),{recursive:true}); await prueba("  dentro",()=>fs.readdirSync(path.join(d,"sub"))); await prueba("  escribe",()=>fs.writeFileSync(path.join(d,"mal"),"x")); await prueba("  lista",()=>fs.readdirSync(d));
  await prueba("  import",async()=>(await import(url.pathToFileURL(p).href)).a);
}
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
    let nueva = |donde: PathBuf| {
        let una = tempfile::Builder::new().prefix("sonda-").tempdir_in(donde).unwrap().keep();
        std::fs::write(una.join("plug.js"), "export const a = 1\n").unwrap();
        std::fs::create_dir(una.join("sub")).unwrap();
        std::fs::write(una.join("sub/b"), "").unwrap();
        nucleo::ruta_real(&una).unwrap()
    };
    let sitios = [casa.clone(), casa.join("AppData/Local/Temp")];
    let leer: Vec<PathBuf> = sitios.iter().cloned().map(nueva).collect();
    let escribir: Vec<PathBuf> = sitios.iter().cloned().map(nueva).collect();
    let con = Restricciones { nivel: Some(Nivel::Cerrado), escribir: escribir.clone(), ..Default::default() };
    println!("{:?}", modulo.cambiar(1, con).is_ok());
    let sueltos: Vec<String> = leer.iter().chain(&escribir).map(|r| r.display().to_string()).collect();
    let proyecto = tempfile::tempdir().unwrap();
    for lista in ["", "1"] {
        let que = PorAbrir {
            proyecto: Some(1),
            quien: Quien::Comando,
            programa: programa.to_string_lossy().into_owned(),
            argumentos: vec!["-e".into(), GUION.replace('\n', " ")],
            carpeta: proyecto.path().into(),
            escribe: true,
            lecturas: leer.clone(),
            ayudantes: None,
            filtro: None,
            sesion_previa: None,
            entorno: vec![
                ("BUN_BE_BUN".into(), "1".into()),
                ("SUELTOS".into(), sueltos.join("|").into()),
                ("MALACATE_SONDA".into(), lista.into()),
            ],
            servicios: Vec::new(),
        };
        let encerrado = modulo.encerrar(que).unwrap().unwrap();
        let mut orden = Command::new(&encerrado.programa);
        orden.args(&encerrado.argumentos).env_clear().envs(encerrado.entorno.iter().cloned());
        let s = orden.output().unwrap();
        println!("=== listar={lista:?}\n{}{}", String::from_utf8_lossy(&s.stdout), String::from_utf8_lossy(&s.stderr));
    }
}
