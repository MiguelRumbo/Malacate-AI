use contratos::motores::*;

pub struct MotorClaude;

impl Motor for MotorClaude {
    fn ia(&self) -> Ia {
        Ia::Claude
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
