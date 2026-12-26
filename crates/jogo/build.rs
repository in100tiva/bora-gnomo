//! Uma chave por crate de modelos: quando o código de um muda, só os modelos dele são refeitos.
use std::path::Path;

fn somar(p: &Path, h: &mut u64) {
    println!("cargo:rerun-if-changed={}", p.display());
    if p.is_dir() {
        let mut v: Vec<_> = std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect();
        v.sort();
        v.iter().for_each(|f| somar(f, h));
    } else {
        for b in std::fs::read(p).unwrap_or_default() {
            *h = (*h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
}

fn main() {
    let raiz = Path::new("..");
    let mut base = 0xcbf2_9ce4_8422_2325;
    for f in ["forja/src", "motor/src/malhas.rs", "jogo/src/acervo.rs"] {
        somar(&raiz.join(f), &mut base);
    }
    for c in ["casas", "postos", "praca", "mata", "engenhocas", "letreiro", "gente", "painel"] {
        let mut h = base;
        somar(&raiz.join(c).join("src"), &mut h);
        println!("cargo:rustc-env=CHAVE_{}={h:016x}", c.to_uppercase());
    }
    // O quintal esculpe com as ferramentas de outros dois.
    let mut h = base;
    for c in ["quintal", "casas", "engenhocas"] {
        somar(&raiz.join(c).join("src"), &mut h);
    }
    println!("cargo:rustc-env=CHAVE_QUINTAL={h:016x}");
    let mut h = 0xcbf2_9ce4_8422_2325;
    for f in ["texturas.rs", "material.rs", "ruido.rs"] {
        somar(&raiz.join("forja/src").join(f), &mut h);
    }
    println!("cargo:rustc-env=CHAVE_TEXTURAS={h:016x}");

    // Ícone e nome do programa no Windows. Sem o compilador de recursos, o jogo sai igual, só que sem ícone.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=icone.ico");
    let mut r = winresource::WindowsResource::new();
    r.set_icon_with_id("icone.ico", "1").set("ProductName", "Bora, Gnomo!").set("FileDescription", "Bora, Gnomo!");
    if let Err(e) = r.compile() {
        println!("cargo:warning=sem ícone: {e}");
    }
}
