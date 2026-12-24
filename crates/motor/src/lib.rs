//! Motor gráfico do jogo sobre wgpu (Vulkan, com DirectX 12 de reserva).
pub mod cena;
pub mod clima;
pub mod desenho;
pub mod gpu;
pub mod malhas;
pub mod relogio;
pub mod texturas;

pub use cena::*;
pub use clima::Clima;
pub use gpu::{Gpu, salvar_png};
pub use malhas::{Id, Reserva};
pub use desenho::Motor;
