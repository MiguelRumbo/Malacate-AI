//! Qué ocupa la sesión de una IA. El total lo informa ella; las partes se estiman con lo que quedó guardado.

use crate::Interno;
use contratos::hilos::*;
use contratos::motores::Ia;

const PARTES: [QueOcupa; 4] = [QueOcupa::Mensajes, QueOcupa::Acciones, QueOcupa::Paquetes, QueOcupa::Propio];

impl Interno {
    pub(crate) fn desglose(&self, hilo: i64, ia: Ia) -> Result<Option<Desglose>, ErrorHilos> {
        let (mut usados, mut paquetes) = (None, Vec::new());
        // Bytes.
        let (mut mensajes, mut acciones) = (0, 0);
        for turno in self.repo.turnos_de(hilo, ia)? {
            for evento in self.repo.eventos_de(turno)? {
                match evento.contenido {
                    Contenido::Mensaje(texto)
                    | Contenido::Agregado(texto)
                    | Contenido::Encargo(texto)
                    | Contenido::Retoma(texto)
                    | Contenido::DeGitHub(texto)
                    | Contenido::Texto(texto) => mensajes += texto.len(),
                    Contenido::AccionInicia { que, .. } => acciones += que.len(),
                    Contenido::AccionTermina { salida, .. } => acciones += salida.len(),
                    Contenido::Inicio { paquete, .. } => paquetes.extend(paquete),
                    Contenido::Contexto { usados: u, ventana } => usados = Some((u, ventana)),
                    Contenido::EspacioLiberado { ia: libre } if libre == ia => {
                        (usados, mensajes, acciones) = (None, 0, 0);
                        paquetes.clear();
                    }
                    _ => {}
                }
            }
        }
        let Some((usados, ventana)) = usados else { return Ok(None) };
        let textos: Option<Vec<usize>> =
            paquetes.iter().map(|id| Some(self.servicios.contexto.paquete(*id).ok()?.texto.len())).collect();
        // Sin un paquete, las partes saldrían mal repartidas.
        let partes = textos.map_or(Vec::new(), |t| repartir(usados, [mensajes, acciones, t.iter().sum()]));
        Ok(Some(Desglose { ia, usados, ventana, partes }))
    }
}

/// 4 bytes por token. Lo que falte para el total es de la propia IA. Si la cuenta se pasa, la IA ya resumió algo por
/// su lado: se encoge en proporción.
fn repartir(usados: u64, bytes: [usize; 3]) -> Vec<ParteUsada> {
    let mut tokens = bytes.map(|b| b.div_ceil(4) as u64);
    let suma: u64 = tokens.iter().sum();
    if suma > usados {
        tokens = tokens.map(|t| (u128::from(t) * u128::from(usados) / u128::from(suma)) as u64);
    }
    let propio = usados - tokens.iter().sum::<u64>();
    let todas = tokens.into_iter().chain([propio]);
    PARTES.into_iter().zip(todas).map(|(que, tokens)| ParteUsada { que, tokens }).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_56_las_partes_suman_el_total() {
        for (usados, bytes) in
            [(100_000, [4_000, 80_000, 12]), (0, [1, 1, 1]), (10, [400, 40, 4]), (7, [0, 0, 0]), (3, [40, 40, 40])]
        {
            let partes = repartir(usados, bytes);
            assert_eq!(partes.iter().map(|p| p.tokens).sum::<u64>(), usados);
        }
        let partes = repartir(100_000, [4_000, 80_000, 12]);
        assert_eq!(partes.iter().map(|p| p.tokens).collect::<Vec<_>>(), [1_000, 20_000, 3, 78_997]);
    }
}
