//! A janela: leva mouse e teclado até o jogo e mostra cada quadro.
use crate::camera::Olhar;
use crate::jogo::{Fase, Jogo, fundo};
use crate::mao::Botao;
use crate::{guarda, sistema};
use glam::{Vec2, vec2};
use motor::Gpu;
use painel::Opcoes;
use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::{Fullscreen, Window, WindowId};

struct Aberta {
    janela: Arc<Window>,
    sup: wgpu::Surface<'static>,
    cfg: wgpu::SurfaceConfiguration,
    jogo: Jogo,
    cheia: bool,
    antes: Instant,
    /// Dedo ou caneta que está fazendo as vezes do mouse.
    dedo: Option<u64>,
    /// Ele acabou de encostar: aperta no quadro seguinte, quando já se sabe o que há embaixo.
    pousou: bool,
    calada: bool,
}

impl Aberta {
    /// `prova` = janela de teste: sem som e sem encostar na partida do jogador.
    fn nova(el: &ActiveEventLoop, prova: bool) -> Result<Aberta, String> {
        let op = guarda::opcoes().filter(|_| !prova);
        let cheia = op.as_ref().is_some_and(|o| o.tela_cheia);
        // Quase a tela toda, em qualquer monitor.
        let tela = el.primary_monitor().map_or(PhysicalSize::new(1920, 1080), |m| m.size());
        let at = sistema::vestir(Window::default_attributes())
            .with_title(sistema::NOME)
            .with_inner_size(PhysicalSize::new(tela.width * 5 / 6, tela.height * 5 / 6))
            .with_position(PhysicalPosition::new(tela.width / 12, tela.height / 24))
            .with_min_inner_size(PhysicalSize::new(960, 540))
            .with_fullscreen(cheia.then_some(Fullscreen::Borderless(None)))
            // Aparece já pintada, para não piscar branca.
            .with_visible(cheia);
        let janela = Arc::new(el.create_window(at).map_err(|e| e.to_string())?);
        // Quem aparece é a luva do jogador.
        janela.set_cursor_visible(false);
        let (gpu, sup) = Gpu::abrir(|i| i.create_surface(janela.clone()).ok())?;
        let sup = sup.ok_or("a janela não aceitou desenho")?;
        let cap = sup.get_capabilities(&gpu.placa);
        // O motor já entrega a cor pronta para a tela: formato sRGB converteria de novo, e os de monitor HDR esperam outra conta.
        let simples = [wgpu::TextureFormat::Bgra8Unorm, wgpu::TextureFormat::Rgba8Unorm];
        let formato = simples.into_iter().find(|f| cap.formats.contains(f)).ok_or("a tela não tem formato de cor simples")?;
        let t = janela.inner_size();
        let cfg = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: formato,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: t.width.max(1),
            height: t.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 1,
            alpha_mode: cap.alpha_modes[0],
            view_formats: vec![],
        };
        sup.configure(&gpu.dev, &cfg);
        // Na primeira vez as texturas levam uns segundos: até lá, um fundo liso.
        if let wgpu::CurrentSurfaceTexture::Success(q) | wgpu::CurrentSurfaceTexture::Suboptimal(q) = sup.get_current_texture() {
            gpu.fila.submit([fundo(&gpu, &q.texture.create_view(&Default::default())).finish()]);
            gpu.fila.present(q);
        }
        // A janela de teste fica escondida: quem está usando o computador não tem nada com isso.
        janela.set_visible(!prova);
        let op = op.unwrap_or_else(|| Opcoes { qualidade: if gpu.dedicada() { 2 } else { 1 }, ..Opcoes::default() });
        let jogo = Jogo::novo(gpu, formato, cfg.width, cfg.height, op, !prova, !prova);
        Ok(Aberta { janela, sup, cfg, jogo, cheia, antes: Instant::now(), dedo: None, pousou: false, calada: false })
    }

    fn quadro(&mut self) {
        use wgpu::CurrentSurfaceTexture as S;
        let quadro = match self.sup.get_current_texture() {
            S::Success(q) | S::Suboptimal(q) => q,
            S::Outdated => return self.sup.configure(&self.jogo.mt.gpu.dev, &self.cfg),
            S::Lost => {
                let gpu = &self.jogo.mt.gpu;
                if let Ok(s) = gpu.instancia.create_surface(self.janela.clone()) {
                    self.sup = s;
                    self.sup.configure(&gpu.dev, &self.cfg);
                }
                return;
            }
            S::Timeout | S::Occluded => return,
            // Só chega aqui com a placa perdida: qualquer outro erro já fechou o jogo com aviso.
            S::Validation => {
                let salva = if self.jogo.guardar() { "A vila foi salva" } else { "A vila está salva até o último amanhecer" };
                crate::avisar(&format!("A placa de vídeo parou de responder. {salva}. Abra o jogo de novo."));
                self.jogo.sair = true;
                return;
            }
        };
        let dt = self.antes.elapsed().as_secs_f32().min(0.05);
        self.antes = Instant::now();
        self.jogo.quadro(dt, &quadro.texture.create_view(&Default::default()));
        self.janela.pre_present_notify();
        self.jogo.mt.gpu.fila.present(quadro);
        if self.jogo.op.tela_cheia != self.cheia {
            self.cheia = self.jogo.op.tela_cheia;
            self.janela.set_fullscreen(self.cheia.then_some(Fullscreen::Borderless(None)));
        }
    }

    /// Minimizada, a vila para e se cala.
    fn escondida(&mut self) -> bool {
        let sim = self.janela.is_minimized() == Some(true);
        if sim != self.calada {
            self.calada = sim;
            self.jogo.sons.calar(sim);
        }
        sim
    }

    fn redimensionar(&mut self, w: u32, h: u32) {
        if w > 0 && h > 0 {
            (self.cfg.width, self.cfg.height) = (w, h);
            self.sup.configure(&self.jogo.mt.gpu.dev, &self.cfg);
            self.jogo.redimensionar(w, h);
        }
    }
}

fn apertar(b: &mut Botao, s: ElementState) {
    let desce = s == ElementState::Pressed;
    (b.apertou, b.soltou, b.segura) = (b.apertou || desce, b.soltou || !desce, desce);
}

/// Passeio na janela de verdade: a câmera anda sozinha pela vila e no fim sai a conta do que o jogador sentiria.
pub struct Passeio {
    pub segundos: f32,
    /// A vila de um dia adiantado, com tudo que o jogador já teria erguido.
    pub mundo: Option<Box<dyn FnOnce(simula::Moldes) -> simula::Mundo>>,
    inicio: Instant,
    antes: Instant,
    t: f32,
    quadros: Vec<f32>,
    placa: Vec<f32>,
}
impl Passeio {
    pub fn novo(segundos: f32, mundo: impl FnOnce(simula::Moldes) -> simula::Mundo + 'static) -> Passeio {
        let agora = Instant::now();
        Passeio { segundos, mundo: Some(Box::new(mundo)), inicio: agora, antes: agora, t: 0.0, quadros: vec![], placa: vec![] }
    }
    /// `true` quando acabou.
    fn passo(&mut self, j: &mut Jogo) -> bool {
        let dt = self.antes.elapsed().as_secs_f32();
        self.antes = Instant::now();
        if j.esperando() {
            return false;
        }
        if let (Fase::Titulo, Some(faz)) = (&j.fase, self.mundo.take_if(|_| matches!(j.fase, Fase::Titulo))) {
            println!("título na tela em {:.1?}", self.inicio.elapsed());
            j.trocar(faz(j.acervo.as_ref().map(|a| a.moldes()).unwrap_or_default()));
            j.fase = Fase::Vila;
            self.antes = Instant::now();
        } else if matches!(j.fase, Fase::Vila) {
            self.t += dt;
            let t = self.t;
            j.orb.quer = Olhar::novo(6.0 * (t * 0.30).sin(), 5.0 * (t * 0.23).cos(), 27.0 + 15.0 * (t * 0.21).sin(), 14.0 + t * 9.0, 0.0);
            // O primeiro segundo é de troca de vila.
            if t > 1.0 {
                self.quadros.push(dt * 1000.0);
                self.placa.push(j.mt.relogio.ms.iter().map(|m| m.1).sum());
            }
        }
        self.t > self.segundos
    }
    fn conta(&mut self) {
        let n = self.quadros.len().max(1);
        let perdidos = self.quadros.iter().filter(|q| **q > 20.0).count();
        for (nome, v) in [("entre quadros", &mut self.quadros), ("placa de vídeo", &mut self.placa)] {
            v.sort_by(f32::total_cmp);
            let em = |f: f32| v.get((v.len() as f32 * f) as usize).or(v.last()).copied().unwrap_or(0.0);
            println!("{nome}: meio {:.1} ms, 95% até {:.1}, 99% até {:.1}, pior {:.1}", em(0.5), em(0.95), em(0.99), em(1.0));
        }
        println!("{n} quadros em {:.0} s, {perdidos} acima de 20 ms", self.t);
    }
}

#[derive(Default)]
struct App {
    aberta: Option<Aberta>,
    erro: Option<String>,
    passeio: Option<Passeio>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.aberta.is_none() {
            match Aberta::nova(el, self.passeio.is_some()) {
                Ok(j) => self.aberta = Some(j),
                Err(e) => {
                    self.erro = Some(e);
                    el.exit();
                }
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, ev: WindowEvent) {
        let Some(a) = &mut self.aberta else { return };
        let j = &mut a.jogo;
        match ev {
            WindowEvent::CloseRequested => {
                j.fechar();
                if j.sair {
                    el.exit();
                }
            }
            WindowEvent::Resized(t) => a.redimensionar(t.width, t.height),
            WindowEvent::CursorMoved { position, .. } => {
                j.e.px = vec2(position.x as f32, position.y as f32);
                // Com o botão apertado o mouse continua avisando de fora da janela.
                j.dentro = j.e.px.cmpge(Vec2::ZERO).all() && j.e.px.cmplt(vec2(a.cfg.width as f32, a.cfg.height as f32)).all();
            }
            WindowEvent::CursorLeft { .. } => j.dentro = false,
            WindowEvent::Touch(t) if a.dedo.is_none_or(|d| d == t.id) => {
                (j.e.px, j.dentro) = (vec2(t.location.x as f32, t.location.y as f32), true);
                let solta = matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled);
                a.pousou |= t.phase == TouchPhase::Started;
                if solta {
                    if std::mem::take(&mut a.pousou) {
                        apertar(&mut j.e.esq, ElementState::Pressed);
                    }
                    apertar(&mut j.e.esq, ElementState::Released);
                }
                a.dedo = (!solta).then_some(t.id);
            }
            WindowEvent::MouseInput { state, button, .. } => match button {
                MouseButton::Left => apertar(&mut j.e.esq, state),
                MouseButton::Right | MouseButton::Middle => apertar(&mut j.e.dir, state),
                _ => {}
            },
            WindowEvent::MouseWheel { delta, .. } => {
                j.e.roda += match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 60.0,
                }
            }
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } => {
                if let PhysicalKey::Code(k) = event.physical_key {
                    if event.state == ElementState::Released {
                        j.teclas.remove(&k);
                    } else {
                        j.teclas.insert(k);
                        if !event.repeat {
                            j.tecla(k);
                        }
                    }
                }
            }
            WindowEvent::Focused(f) => {
                j.em_foco = f;
                if !f {
                    // Fora da janela nada fica apertado para sempre.
                    j.teclas.clear();
                    for b in [&mut j.e.esq, &mut j.e.dir] {
                        if b.segura {
                            apertar(b, ElementState::Released);
                        }
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                a.quadro();
                if std::mem::take(&mut a.pousou) {
                    apertar(&mut a.jogo.e.esq, ElementState::Pressed);
                }
                if a.jogo.sair {
                    el.exit();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        match (&mut self.aberta, &mut self.passeio) {
            // O Windows não pede desenho a uma janela invisível.
            (Some(a), Some(p)) => {
                a.quadro();
                if p.passo(&mut a.jogo) {
                    el.exit();
                }
            }
            (Some(a), None) => {
                let para = a.escondida();
                el.set_control_flow(if para { ControlFlow::Wait } else { ControlFlow::Poll });
                if !para {
                    a.janela.request_redraw();
                }
            }
            _ => {}
        }
    }
}

pub fn rodar(passeio: Option<Passeio>) -> Result<(), String> {
    let el = EventLoop::new().map_err(|e| e.to_string())?;
    el.set_control_flow(ControlFlow::Poll);
    let mut app = App { passeio, ..App::default() };
    el.run_app(&mut app).map_err(|e| e.to_string())?;
    if let Some(p) = &mut app.passeio {
        p.conta();
    }
    app.erro.map_or(Ok(()), Err)
}
