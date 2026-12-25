use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

/// Hace lo mismo con cada cosa, varias a la vez, y devuelve los resultados en el mismo orden. Para lo que espera a otro
/// programa, como git.
pub fn a_la_vez<T: Sync, R: Send>(cosas: &[T], hacer: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let siguiente = AtomicUsize::new(0);
    let trabajar = || {
        let mut hechas = Vec::new();
        while let Some((n, cosa)) =
            Some(siguiente.fetch_add(1, Ordering::Relaxed)).and_then(|n| Some((n, cosas.get(n)?)))
        {
            hechas.push((n, hacer(cosa)));
        }
        hechas
    };
    let manos = thread::available_parallelism().map_or(2, usize::from).clamp(2, 8).min(cosas.len());
    let mut hechas: Vec<(usize, R)> = thread::scope(|s| {
        let manos: Vec<_> = (0..manos).map(|_| s.spawn(trabajar)).collect();
        // Si una se rompe, se rompe quien la llamó: un hueco descolocaría a las demás.
        manos.into_iter().flat_map(|m| m.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    });
    hechas.sort_unstable_by_key(|(n, _)| *n);
    hechas.into_iter().map(|(_, r)| r).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn salen_todas_y_en_orden() {
        let cosas: Vec<u64> = (0..100).collect();
        assert_eq!(a_la_vez(&cosas, |n| n * 2), cosas.iter().map(|n| n * 2).collect::<Vec<_>>());
        assert!(a_la_vez(&[] as &[u8], |n| *n).is_empty());
        let empezo = std::time::Instant::now();
        a_la_vez(&[(); 8], |()| thread::sleep(std::time::Duration::from_millis(50)));
        assert!(empezo.elapsed().as_millis() < 380, "una por una serían 400 ms");
    }
}
