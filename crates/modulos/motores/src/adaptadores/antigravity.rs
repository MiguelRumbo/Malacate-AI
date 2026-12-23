use contratos::motores::*;

pub struct MotorAntigravity;

impl Motor for MotorAntigravity {
    fn ia(&self) -> Ia {
        Ia::Antigravity
    }
    fn version(&self) -> Result<String, ErrorMotor> {
        Err(ErrorMotor::NoDisponible("sin construir".into()))
    }
    fn modelos(&self) -> Result<Vec<Modelo>, ErrorMotor> {
        Err(ErrorMotor::NoDisponible("sin construir".into()))
    }
    fn cuota(&self) -> Result<Vec<Ventana>, ErrorMotor> {
        Err(ErrorMotor::NoDisponible("sin construir".into()))
    }
    fn iniciar(&self, _pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        Err(ErrorMotor::NoDisponible("sin construir".into()))
    }
}
