use crate::bloquear;
use contratos::avisos::Aviso;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct Avisos(Arc<Mutex<Vec<Sender<Aviso>>>>);

impl Avisos {
    pub fn publicar(&self, aviso: Aviso) {
        bloquear(&self.0).retain(|oyente| oyente.send(aviso.clone()).is_ok());
    }

    pub fn escuchar(&self) -> Receiver<Aviso> {
        let (envia, recibe) = channel();
        bloquear(&self.0).push(envia);
        recibe
    }
}
