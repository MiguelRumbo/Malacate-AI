//! Lo que cada módulo ofrece a los demás: tipos y servicios, sin lógica.

pub mod actualizaciones;
pub mod agenda;
pub mod agentes;
pub mod aislamiento;
pub mod ajustes;
pub mod aprendizaje;
pub mod avisos;
pub mod balanceador;
pub mod bases;
pub mod capacidades;
pub mod comparaciones;
pub mod consumo;
pub mod contexto;
pub mod credenciales;
pub mod cuotas;
pub mod delegacion;
pub mod docker;
pub mod equipo;
pub mod escritorio;
pub mod extensiones;
pub mod git;
pub mod github;
pub mod hilos;
pub mod instrucciones;
pub mod motores;
pub mod navegador;
pub mod nube;
pub mod permisos;
pub mod pipelines;
pub mod proyectos;
pub mod reparto;
pub mod respaldos;
pub mod terminal;

#[cfg(test)]
mod tipos;
