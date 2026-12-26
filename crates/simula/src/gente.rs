//! Quem mora na vila: manias, fases da vida e o que cada um está fazendo.
use crate::Recurso;
use crate::obra::Posto;
use crate::sopa::Ingrediente;
use forja::ruido::Dado;
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// Mania de cada um. A ordem é a mesma do crate que esculpe os gnomos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Jeito {
    Dorminhoco,
    Teimoso,
    Fingido,
    Fujao,
    Tagarela,
    Caprichoso,
    DoContra,
    Medroso,
}

impl Jeito {
    pub const TODOS: [Jeito; 8] = [
        Jeito::Dorminhoco,
        Jeito::Teimoso,
        Jeito::Fingido,
        Jeito::Fujao,
        Jeito::Tagarela,
        Jeito::Caprichoso,
        Jeito::DoContra,
        Jeito::Medroso,
    ];
    /// Nome, sinal para reconhecer, truque para lidar.
    fn texto(self) -> [&'static str; 3] {
        match self {
            Jeito::Dorminhoco => ["Dorminhoco", "Gorro caído no olho.", "Deixe dormir: o cochilo rende luz em dobro."],
            Jeito::Teimoso => ["Cabeça-dura", "Finca o pé e cruza os braços.", "Não cutuque. Pegue e solte no posto: aí ninguém segura."],
            Jeito::Fingido => ["Fingido", "Martela sem encostar. Não sai poeira nem som.", "Cutuque no meio do teatro: trabalha em dobro."],
            Jeito::Fujao => ["Andarilho", "Trouxinha nas costas e olho na mata.", "Deixe sumir de vez em quando: volta com um achado."],
            Jeito::Tagarela => ["Tagarela", "Mãos abanando. O vizinho larga o serviço junto.", "De dia, ponha longe dos outros. À noite, perto do vigia."],
            Jeito::Caprichoso => ["Caprichoso", "Refaz tudo e não entrega.", "Cutuque só na hora em que se afasta e admira: vale por três."],
            Jeito::DoContra => ["Do contra", "Roupa do avesso.", "Ponha na cama: sai dali e vai trabalhar. Até de noite."],
            Jeito::Medroso => ["Medroso", "Barril tremendo, com dois olhos.", "Ponha de vigia: ouve o ladrão antes de todos."],
        }
    }
    pub fn nome(self) -> &'static str {
        self.texto()[0]
    }
    pub fn sinal(self) -> &'static str {
        self.texto()[1]
    }
    pub fn truque(self) -> &'static str {
        self.texto()[2]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Fase {
    Crianca,
    Adulto,
    Velho,
}
/// Dias vividos em que cada fase começa e em que a vida acaba.
pub const ADULTO: u32 = 3;
pub const VELHO: u32 = 40;
pub const FIM: u32 = 47;

/// Para que o gnomo está andando.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Motivo {
    Posto,
    Entrega(u32),
    Cama(u32),
    Esconder(u32),
    Conversa(u32),
    Mesa,
    Fogueira,
    Casa,
    Obra(u32),
    Passeio,
    Fuga,
    Chegada,
    Despedida,
    /// Vai bater no ladrão deste número.
    Castigo(u32),
    /// Vai buscar ingrediente na mata deste lado.
    Mata(usize),
    /// Foge da chuva para debaixo de um teto.
    Abrigo,
    /// Vai varrer a neve deste posto.
    Neve(u32),
    /// Vai mexer a sopa.
    Panela,
}

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum Fazer {
    #[default]
    Parado,
    Andar(Motivo),
    Trabalhar,
    Vigiar,
    Descarregar(u32),
    Construir(u32),
    /// Aviso de que vai parar.
    Bocejar,
    /// Sono de dia: rende vaga-lume.
    Cochilar,
    Espreguicar,
    /// Teatro de trabalho: não rende nada.
    Fingir,
    /// Braços cruzados no lugar, até alguém carregar.
    Empacar,
    Esconder(u32),
    Conversar(u32),
    /// Refaz e admira a mesma peça.
    Admirar,
    Birra,
    Comer,
    Sentar,
    Comemorar,
    Assustar,
    Acordar,
    Mao,
    Voar,
    Tombo,
    /// Sono da noite, dentro de casa (o número é o da casa).
    Dormir(Option<u32>),
    /// Passeando na mata até amanhã.
    Fora,
    /// Dentro do barril que o Meião levou.
    Levado(u32),
    Despedir,
    /// Em volta da estaca, com o ladrão deste número.
    Castigar(u32),
    /// Sumido na mata deste lado, atrás de ingrediente.
    Buscar(usize),
    /// Varrendo a neve deste posto.
    Varrer(u32),
    /// Com a colher na panela.
    Mexer,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Gnomo {
    pub id: u32,
    pub nome: String,
    pub cla: String,
    pub jeito: Jeito,
    /// Trança no lugar da barba.
    pub tranca: bool,
    /// Semente da aparência.
    pub semente: u64,
    /// Nome e semente de quem deixou o gorro de herança.
    pub gorro_de: Option<(String, u64)>,
    /// Mania dessa pessoa: é ela que dá a cor ao gorro.
    #[serde(default)]
    pub gorro_jeito: Option<Jeito>,
    pub dias: u32,
    pub posto: Option<Posto>,
    /// O jogador já descobriu a mania.
    pub revelado: bool,
    /// 0 = emburrado, 10 = radiante.
    pub disposicao: f32,
    /// Vaga-lumes que os cochilos já renderam na vida.
    pub luz: u32,
    pub entregou: [u32; 5],

    pub p: Vec2,
    pub alto: f32,
    pub giro: f32,
    pub fazer: Fazer,
    /// Segundos desde que começou a fazer isso, e quando acaba.
    pub t: f32,
    pub ate: f32,
    pub rota: Vec<Vec2>,
    /// Velocidade de agora, em u/s: a animação do passo segue isto.
    pub vel: f32,
    pub v: Vec3,
    pub carga: Option<(Recurso, u32)>,
    /// Ingredientes que traz da mata.
    #[serde(default)]
    pub cesta: Vec<Ingrediente>,
    /// Quanto falta da peça da vez, 0 a 1.
    pub monte: f32,
    /// Segundos de trabalho até bater a preguiça.
    pub folego: f32,
    /// Segundos em ritmo dobrado depois de um cutucão certo.
    pub animo: f32,
    /// Segundos sem pegar a preguiça do vizinho.
    pub imune: f32,
    /// Quantas vezes foi acordado sem descansar: cada uma encurta o fôlego.
    pub atraso: u8,
    /// Anel do vaga-lume, 0 a 1.
    pub sono: f32,
    pub toques: [f32; 2],
    /// Está na mão, mas ainda dormindo.
    pub dormindo: bool,
    pub cama: Option<u32>,
    pub comeu: bool,
    /// Já foi mandado trabalhar antes da hora.
    pub cedo: bool,
    /// Obra para a qual foi chamado.
    pub chamado: Option<u32>,
    /// Lugar que fica com ele quando cair da mão.
    #[serde(skip)]
    pub(crate) mira: Option<u32>,
    pub calado: f32,
}

impl Gnomo {
    pub fn novo(id: u32, jeito: Jeito, nome: &str, cla: &str, tranca: bool, dias: u32, semente: u64) -> Self {
        Gnomo {
            id,
            nome: nome.into(),
            cla: cla.into(),
            jeito,
            tranca,
            semente,
            gorro_de: None,
            gorro_jeito: None,
            dias,
            posto: None,
            revelado: false,
            disposicao: 6.5,
            luz: 0,
            entregou: [0; 5],
            p: Vec2::ZERO,
            alto: 0.0,
            giro: 0.0,
            fazer: Fazer::Parado,
            t: 0.0,
            ate: 1.0,
            rota: vec![],
            vel: 0.0,
            v: Vec3::ZERO,
            carga: None,
            cesta: vec![],
            monte: 0.0,
            folego: 40.0,
            animo: 0.0,
            imune: 0.0,
            atraso: 0,
            sono: 0.0,
            toques: [-99.0; 2],
            dormindo: false,
            cama: None,
            comeu: true,
            cedo: false,
            chamado: None,
            mira: None,
            calado: 0.0,
        }
    }
    /// O nome da mania, que concorda com quem usa trança.
    pub fn mania(&self) -> &'static str {
        match self.jeito {
            Jeito::Dorminhoco if self.tranca => "Dorminhoca",
            Jeito::Fingido if self.tranca => "Fingida",
            Jeito::Fujao if self.tranca => "Andarilha",
            Jeito::Caprichoso if self.tranca => "Caprichosa",
            Jeito::Medroso if self.tranca => "Medrosa",
            j => j.nome(),
        }
    }
    pub fn fase(&self) -> Fase {
        match self.dias {
            0..ADULTO => Fase::Crianca,
            ADULTO..VELHO => Fase::Adulto,
            _ => Fase::Velho,
        }
    }
    /// Idade que aparece na ficha. Gnomo vive uns 110 anos.
    pub fn anos(&self) -> u32 {
        14 + 2 * self.dias
    }
    /// 0 = inteiro, 1 = caindo pelas tabelas. A postura do corpo mostra isto.
    pub fn cansaco(&self) -> f32 {
        (1.0 - self.folego / 40.0).clamp(0.0, 1.0) * 0.7 + (1.0 - self.disposicao / 10.0) * 0.3
    }
    /// Está de corpo mole, à vista de todos.
    pub fn mole(&self) -> bool {
        matches!(self.fazer, Fazer::Cochilar | Fazer::Fingir | Fazer::Empacar | Fazer::Esconder(_) | Fazer::Conversar(_) | Fazer::Admirar | Fazer::Andar(Motivo::Fuga))
    }
    /// Dá para a mão alcançar agora?
    pub fn visivel(&self) -> bool {
        !matches!(self.fazer, Fazer::Dormir(Some(_)) | Fazer::Fora | Fazer::Levado(_) | Fazer::Esconder(_) | Fazer::Buscar(_))
    }
}

/// Nome e se combina com trança.
const NOMES: [(&str, bool); 30] = [
    ("Tutano", false),
    ("Fubá", true),
    ("Bilro", false),
    ("Quirera", true),
    ("Sabugo", false),
    ("Pipoca", true),
    ("Chumaço", false),
    ("Moringa", true),
    ("Tição", false),
    ("Pamonha", true),
    ("Cambito", false),
    ("Tramela", true),
    ("Rabicó", false),
    ("Cuia", true),
    ("Bocó", false),
    ("Mexerica", true),
    ("Sarrafo", false),
    ("Xodó", true),
    ("Jiló", false),
    ("Gambiarra", true),
    ("Serelepe", false),
    ("Arruda", true),
    ("Tamborim", false),
    ("Faísca", true),
    ("Beiçola", false),
    ("Carrapeta", true),
    ("Caçarola", true),
    ("Toucinho", false),
    ("Paçoca", true),
    ("Zabumba", false),
];
pub const CLAS: [&str; 6] = ["da Bota Velha", "do Dedal", "da Luva Perdida", "do Toco", "da Panela", "do Botão"];

/// Nome que ninguém vivo usa, se é de trança, e o clã.
pub fn batizar(usados: &[String], d: &mut Dado) -> (&'static str, bool, &'static str) {
    let livres: Vec<_> = NOMES.iter().filter(|n| !usados.iter().any(|u| u == n.0)).collect();
    let (nome, tranca) = if livres.is_empty() { *d.escolhe(&NOMES) } else { **d.escolhe(&livres) };
    (nome, tranca, d.escolhe(&CLAS))
}
