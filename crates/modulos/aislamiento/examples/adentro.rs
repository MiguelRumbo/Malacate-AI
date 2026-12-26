//! Hace de Malacate en las pruebas: lo mismo que su `main` cuando lo abren para encerrar.

use std::process::ExitCode;

fn main() -> ExitCode {
    aislamiento::atender(std::env::args_os().skip(1)).unwrap_or(ExitCode::from(2))
}
