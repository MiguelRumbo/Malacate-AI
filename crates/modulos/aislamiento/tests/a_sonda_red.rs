//! Temporal: qué red deja Windows a un programa encerrado, según cómo se pida.
#![cfg(windows)]
use mxc_sdk::v1::policy::*;
use mxc_sdk::v1::{self, ContainerRequest, FilesystemPolicy, SpawnOptions, UiPolicy};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

fn libre() -> u16 {
    TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn eco() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let p = l.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for t in l.incoming().flatten() {
            let mut t = t;
            let _ = t.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        }
    });
    p
}

fn uno(nombre: &str, puertos_libres: &dyn Fn(u16, u16) -> NetworkPolicy) {
    let (abierto, cerrado, suyo) = (eco(), eco(), libre());
    let carpeta = std::env::temp_dir().join(format!("sonda-{suyo}"));
    std::fs::create_dir_all(&carpeta).unwrap();
    let guion = format!(
        "$ErrorActionPreference='Continue'; $l=[Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,{suyo}); $l.Start(); \
         function Va($n,$h,$p){{ $c=[Net.Sockets.TcpClient]::new(); try {{ $ok=$c.ConnectAsync($h,$p).Wait(3000); \\\"$n $h $p $ok\\\" }} catch {{ \\\"$n $h $p no: $($_.Exception.InnerException.InnerException.Message)\\\" }} }}; \
         Va 'propio' '127.0.0.1' {suyo}; Va 'permitido' '127.0.0.1' {abierto}; Va 'prohibido' '127.0.0.1' {cerrado}; Va 'internet' '1.1.1.1' 443; \
         Start-Sleep -Seconds 4; \\\"desde fuera $($l.Pending())\\\""
    );
    let pedido = ContainerRequest {
        filesystem: Some(FilesystemPolicy {
            readwrite_paths: vec![carpeta.to_string_lossy().into()],
            ..Default::default()
        }),
        network: Some(puertos_libres(abierto, suyo)),
        ui: Some(UiPolicy { disable: false, ..Default::default() }),
        working_directory: Some(carpeta.to_string_lossy().into()),
        environment: Some(std::env::vars().collect()),
        ..ContainerRequest::new(format!(
            "C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\powershell.exe -NoProfile -Command \"{guion}\""
        ))
    };
    println!("=== {nombre} (permitido {abierto}, prohibido {cerrado}, propio {suyo})");
    let mut p = match v1::spawn(pedido, SpawnOptions::default()) {
        Ok(p) => p,
        Err(e) => return println!("no abre: {e}"),
    };
    drop(p.take_stdin());
    let toca = std::thread::spawn(move || {
        for _ in 0..60 {
            let r = TcpStream::connect_timeout(&([127, 0, 0, 1], suyo).into(), Duration::from_millis(300));
            if r.is_ok() {
                std::thread::sleep(Duration::from_secs(20));
                return "conectó".to_string();
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        "nunca".into()
    });
    let (mut a, mut b) = (String::new(), String::new());
    let mut e = p.take_stderr().unwrap();
    let h = std::thread::spawn(move || {
        let _ = e.read_to_string(&mut b);
        b
    });
    let _ = p.take_stdout().unwrap().read_to_string(&mut a);
    let _ = p.wait();
    println!("{a}{}\nhost a su servidor: {}", h.join().unwrap(), toca.join().unwrap());
}

#[test]
fn sonda() {
    println!("{:?}", v1::available_backends());
    let entra = |d, h| Some(NetworkIngressPolicy { default: Some(d), host_loopback: Some(h) });
    let regla = |cidr: &str, p: u16| NetworkRulePolicy {
        to: Some(vec![NetworkPeerPolicy::new(cidr)]),
        ports: Some(vec![NetworkPortPolicy { protocol: Some(NetworkProtocol::Tcp), port: Some(p), end_port: None }]),
    };
    let (si, no) = (NetworkAction::Allow, NetworkAction::Deny);
    let rango = |cidr: &str, a: u16, b: u16| NetworkRulePolicy {
        to: Some(vec![NetworkPeerPolicy::new(cidr)]),
        ports: Some(vec![NetworkPortPolicy { protocol: Some(NetworkProtocol::Tcp), port: Some(a), end_port: Some(b) }]),
    };
    let menos = |a: u16, s: u16| {
        let (x, y) = (a.min(s), a.max(s));
        [(1, x - 1), (x + 1, y - 1), (y + 1, 65535)]
            .into_iter()
            .filter(|(a, b)| a <= b)
            .map(|(a, b)| rango("127.0.0.0/8", a, b))
            .collect::<Vec<_>>()
    };
    let salida = |allow, deny| Some(NetworkEgressPolicy { default: Some(no), allow: Some(allow), deny });
    uno("negar los demás", &|a, s| NetworkPolicy {
        egress: salida(vec![regla("127.0.0.1/32", a), regla("127.0.0.1/32", s)], Some(menos(a, s))),
        ingress: entra(si, si),
        runtime_config: None,
    });
    uno("negar toda la vuelta", &|a, _| NetworkPolicy {
        egress: salida(vec![regla("10.9.8.7/32", a)], Some(vec![rango("127.0.0.0/8", 1, 65535)])),
        ingress: entra(si, si),
        runtime_config: None,
    });
    uno("sin vuelta del equipo", &|a, s| NetworkPolicy {
        egress: salida(vec![regla("127.0.0.1/32", a), regla("127.0.0.1/32", s)], None),
        ingress: entra(no, no),
        runtime_config: None,
    });
    uno("sin vuelta del equipo, con entrada", &|a, s| NetworkPolicy {
        egress: salida(vec![regla("127.0.0.1/32", a), regla("127.0.0.1/32", s)], None),
        ingress: entra(si, no),
        runtime_config: None,
    });
    uno("sin nada", &|_, _| NetworkPolicy {
        egress: Some(NetworkEgressPolicy { default: Some(no), allow: None, deny: None }),
        ingress: entra(no, si),
        runtime_config: None,
    });
    panic!("para ver lo de arriba");
}
