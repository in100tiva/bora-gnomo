//! A janela: leva mouse e teclado até o jogo e mostra cada quadro.
use crate::camera::Olhar;
use crate::jogo::{Fase, Jogo, fundo, montar};
use crate::mao::Botao;
use crate::{guarda, sistema};
use glam::{Vec2, vec2};
use motor::{Gpu, Motor};
use painel::Opcoes;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use tela::Tela;
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

/// A janela já na tela e o motor ainda se montando em outro fio. Na primeira vez são uns segundos, e janela que não
/// atende nesse tempo ganha do sistema um "não está respondendo".
struct Abrindo {
    janela: Arc<Window>,
    sup: wgpu::Surface<'static>,
    cfg: wgpu::SurfaceConfiguration,
    gpu: Gpu,
    op: Opcoes,
    /// Onde o mouse está, para o primeiro clique valer. Fora da janela até ele dizer.
    px: Vec2,
    dentro: bool,
    fio: JoinHandle<(Motor, Tela)>,
}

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

impl Abrindo {
    /// `prova` = janela de teste: escondida, sem som e sem encostar na partida do jogador.
    fn nova(el: &ActiveEventLoop, prova: bool) -> Result<Abrindo, String> {
        let op = guarda::opcoes().filter(|_| !prova);
        let cheia = op.as_ref().is_some_and(|o| o.tela_cheia);
        // Quase a tela toda, no monitor principal.
        let principal = el.primary_monitor();
        let (canto, tela) = principal.as_ref().map_or((PhysicalPosition::new(0, 0), PhysicalSize::new(1920, 1080)), |m| (m.position(), m.size()));
        let at = sistema::vestir(Window::default_attributes())
            .with_title(sistema::NOME)
            .with_inner_size(PhysicalSize::new(tela.width * 5 / 6, tela.height * 5 / 6))
            .with_position(lugar(canto, tela))
            .with_min_inner_size(PhysicalSize::new(960, 540))
            .with_fullscreen(cheia.then_some(Fullscreen::Borderless(principal)))
            // Aparece já pintada, para não piscar branca.
            .with_visible(cheia);
        let janela = Arc::new(el.create_window(at).map_err(|e| e.to_string())?);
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
        let op = op.unwrap_or_else(|| Opcoes { qualidade: if gpu.dedicada() { 2 } else { 1 }, ..Opcoes::default() });
        let (g, o, w, h) = (gpu.clone(), op.clone(), cfg.width, cfg.height);
        let fio = std::thread::spawn(move || montar(g, formato, w, h, &o));
        let a = Abrindo { janela, sup, cfg, gpu, op, px: Vec2::NEG_ONE, dentro: false, fio };
        a.pintar();
        // A janela de teste fica escondida: quem está usando o computador não tem nada com isso.
        a.janela.set_visible(!prova);
        Ok(a)
    }
    /// Um fundo liso, da cor da tela de espera.
    fn pintar(&self) {
        if let wgpu::CurrentSurfaceTexture::Success(q) | wgpu::CurrentSurfaceTexture::Suboptimal(q) = self.sup.get_current_texture() {
            self.gpu.fila.submit([fundo(&self.gpu, &q.texture.create_view(&Default::default())).finish()]);
            self.gpu.fila.present(q);
        }
    }
    fn atender(&mut self, ev: WindowEvent) {
        mouse(&ev, &mut self.px, &mut self.dentro, self.cfg.width, self.cfg.height);
        match ev {
            WindowEvent::Resized(t) if t.width > 0 && t.height > 0 => {
                (self.cfg.width, self.cfg.height) = (t.width, t.height);
                self.sup.configure(&self.gpu.dev, &self.cfg);
            }
            WindowEvent::RedrawRequested => self.pintar(),
            _ => {}
        }
    }
    fn pronta(self, prova: bool) -> Result<Aberta, String> {
        let mut jogo = Jogo::novo(self.fio.join().map_err(|_| "o motor não se montou")?, self.op, !prova, !prova);
        // A janela pode ter mudado de tamanho na espera, e o jogador pode ter ido para outra.
        jogo.redimensionar(self.cfg.width, self.cfg.height);
        (jogo.e.px, jogo.dentro, jogo.em_foco) = (self.px, self.dentro, self.janela.has_focus());
        // Daqui em diante quem aparece é a luva do jogador.
        self.janela.set_cursor_visible(false);
        Ok(Aberta { cheia: jogo.op.tela_cheia, janela: self.janela, sup: self.sup, cfg: self.cfg, jogo, antes: Instant::now(), dedo: None, pousou: false, calada: false })
    }
}

impl Aberta {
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
        // Voltar de minimizada repete o tamanho que já se tinha: refazer tudo daria um tranco à toa.
        if w > 0 && h > 0 && (w, h) != (self.cfg.width, self.cfg.height) {
            (self.cfg.width, self.cfg.height) = (w, h);
            self.sup.configure(&self.jogo.mt.gpu.dev, &self.cfg);
            self.jogo.redimensionar(w, h);
        }
    }
}

/// Onde o mouse está e se é dentro da janela, que mede `w` por `h`.
fn mouse(ev: &WindowEvent, px: &mut Vec2, dentro: &mut bool, w: u32, h: u32) {
    match ev {
        // Com o botão apertado ele continua avisando de fora dela.
        WindowEvent::CursorMoved { position, .. } => {
            *px = vec2(position.x as f32, position.y as f32);
            *dentro = px.cmpge(Vec2::ZERO).all() && px.cmplt(vec2(w as f32, h as f32)).all();
        }
        // Quem vai a outra janela e volta com o mouse parado só avisa a saída e a entrada, no Windows. O lugar é o de antes.
        WindowEvent::CursorEntered { .. } => *dentro = true,
        WindowEvent::CursorLeft { .. } => *dentro = false,
        _ => {}
    }
}
fn apertar(b: &mut Botao, s: ElementState) {
    let desce = s == ElementState::Pressed;
    (b.apertou, b.soltou, b.segura) = (b.apertou || desce, b.soltou || !desce, desce);
}
/// As teclas valem pelo lugar, menos o Z e o Y: no teclado alemão um está no lugar do outro, e quem desfaz procura a letra.
fn escrita(k: KeyCode, letra: &Key) -> KeyCode {
    match letra.to_text() {
        Some("z" | "Z") if k == KeyCode::KeyY => KeyCode::KeyZ,
        Some("y" | "Y") if k == KeyCode::KeyZ => KeyCode::KeyY,
        _ => k,
    }
}
/// De quem é o toque depois deste aviso. Dono é quem encosta: caneta que só paira também avisa, e vai embora sem se despedir.
fn dono(antes: Option<u64>, fase: TouchPhase, id: u64) -> Option<u64> {
    match fase {
        TouchPhase::Started => Some(id),
        TouchPhase::Moved => antes,
        TouchPhase::Ended | TouchPhase::Cancelled => None,
    }
}
/// Canto da janela, um pouco para dentro do monitor principal. No Linux a posição conta do canto de todos os monitores juntos.
fn lugar(canto: PhysicalPosition<i32>, tela: PhysicalSize<u32>) -> PhysicalPosition<i32> {
    PhysicalPosition::new(canto.x + tela.width as i32 / 12, canto.y + tela.height as i32 / 24)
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
    abrindo: Option<Abrindo>,
    aberta: Option<Aberta>,
    erro: Option<String>,
    passeio: Option<Passeio>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.aberta.is_none() && self.abrindo.is_none() {
            match Abrindo::nova(el, self.passeio.is_some()) {
                Ok(a) => self.abrindo = Some(a),
                Err(e) => {
                    self.erro = Some(e);
                    el.exit();
                }
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, ev: WindowEvent) {
        if ev == WindowEvent::CloseRequested
            && let Some(a) = self.abrindo.take()
        {
            // Sumir da tela é já; o programa acaba quando o outro fio soltar a placa.
            a.janela.set_visible(false);
            let _ = a.fio.join();
            return el.exit();
        }
        if let Some(a) = &mut self.abrindo {
            return a.atender(ev);
        }
        let Some(a) = &mut self.aberta else { return };
        let j = &mut a.jogo;
        mouse(&ev, &mut j.e.px, &mut j.dentro, a.cfg.width, a.cfg.height);
        match ev {
            WindowEvent::CloseRequested => {
                j.fechar();
                if j.sair {
                    el.exit();
                } else {
                    // Mandaram fechar pela barra de tarefas, com a janela minimizada ou atrás de outra: sem vir à frente, ninguém leria o aviso.
                    a.janela.set_minimized(false);
                    a.janela.focus_window();
                }
            }
            WindowEvent::Resized(t) => a.redimensionar(t.width, t.height),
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
                a.dedo = dono(a.dedo, t.phase, t.id);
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
                            j.tecla(escrita(k, &event.logical_key));
                        }
                    }
                }
            }
            WindowEvent::Focused(f) => {
                j.em_foco = f;
                if !f {
                    // Fora da janela nada fica apertado para sempre, e largar assim não é clicar.
                    j.teclas.clear();
                    (j.e.esq, j.e.dir) = Default::default();
                    // O sistema toma o dedo sem avisar que ele saiu.
                    (a.dedo, a.pousou) = (None, false);
                    if self.passeio.is_none() {
                        j.largar();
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
                // Enquanto se arrasta a janela, o Windows só entrega pedidos de pintura: sem este, o jogo congelaria.
                if self.passeio.is_none() && a.janela.is_minimized() != Some(true) {
                    a.janela.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if let Some(a) = self.abrindo.take_if(|a| a.fio.is_finished()) {
            match a.pronta(self.passeio.is_some()) {
                Ok(a) => self.aberta = Some(a),
                Err(e) => {
                    self.erro = Some(e);
                    el.exit();
                }
            }
        }
        match (&mut self.aberta, &mut self.passeio) {
            (None, _) => el.set_control_flow(ControlFlow::wait_duration(Duration::from_millis(15))),
            // O Windows não pede desenho a uma janela invisível.
            (Some(a), Some(p)) => {
                el.set_control_flow(ControlFlow::Poll);
                a.quadro();
                if a.jogo.sair {
                    self.erro = Some("o jogo se fechou no meio do passeio".into());
                }
                if p.passo(&mut a.jogo) || a.jogo.sair {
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
        }
    }
}

pub fn rodar(passeio: Option<Passeio>) -> Result<(), String> {
    let el = EventLoop::new().map_err(|e| e.to_string())?;
    el.set_control_flow(ControlFlow::Poll);
    let mut app = App { passeio, ..App::default() };
    el.run_app(&mut app).map_err(|e| e.to_string())?;
    if let Some(e) = app.erro {
        return Err(e);
    }
    app.passeio.iter_mut().for_each(Passeio::conta);
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use winit::event::DeviceId;

    #[test]
    fn o_mouse_que_volta_sem_se_mexer_vale_onde_estava() {
        let (device_id, mut px, mut dentro) = (DeviceId::dummy(), Vec2::NEG_ONE, false);
        let mut chega = |ev| {
            mouse(&ev, &mut px, &mut dentro, 1600, 900);
            (px.x, dentro)
        };
        let anda = |x| WindowEvent::CursorMoved { device_id, position: PhysicalPosition::new(x, 30.0) };
        assert_eq!(chega(anda(700.0)), (700.0, true));
        assert_eq!(chega(WindowEvent::CursorLeft { device_id }), (700.0, false));
        assert_eq!(chega(WindowEvent::CursorEntered { device_id }), (700.0, true));
        // A régua arrastada para fora da janela.
        assert_eq!(chega(anda(1640.0)), (1640.0, false));
    }

    #[test]
    fn caneta_que_so_paira_nao_vira_dona_do_toque() {
        use TouchPhase::*;
        let mut d: Option<u64> = None;
        for (fase, id, fica) in [(Moved, 5, None), (Started, 9, Some(9)), (Moved, 9, Some(9)), (Ended, 9, None), (Moved, 12, None), (Started, 13, Some(13))] {
            // O mesmo filtro do evento: só o dono, ou qualquer um quando não há dono.
            assert!(d.is_none_or(|x| x == id), "{fase:?} de {id} seria ignorado: o dono ainda é {d:?}");
            d = dono(d, fase, id);
            assert_eq!(d, fica);
        }
    }

    #[test]
    fn desfazer_vale_pela_letra_e_andar_pelo_lugar() {
        use KeyCode::*;
        for (lugar, letra, vale) in [(KeyY, "z", KeyZ), (KeyZ, "Y", KeyY), (KeyZ, "Z", KeyZ), (KeyY, "y", KeyY), (KeyW, "z", KeyW), (KeyZ, "w", KeyZ)] {
            assert_eq!(escrita(lugar, &Key::Character(letra.into())), vale, "{lugar:?} com {letra} escrito");
        }
    }

    #[test]
    fn a_janela_nasce_no_monitor_principal() {
        for ((x, y), (w, h), certo) in [((0, 0), (1920, 1080), (160, 45)), ((1920, 0), (1920, 1080), (2080, 45)), ((-2560, -200), (2560, 1440), (-2347, -140))] {
            assert_eq!(lugar(PhysicalPosition::new(x, y), PhysicalSize::new(w, h)), PhysicalPosition::new(certo.0, certo.1));
        }
    }
}
