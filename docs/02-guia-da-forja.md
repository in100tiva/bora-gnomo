# Guia da Forja

Como fazer um modelo 3D do jogo só com código. Vale para gente e para agente.

## O mundo

- **Escala:** 1 u = um gnomo adulto sem gorro. Com gorro, 1,45 u. Um lápis tem 4,2 u, uma moeda 0,55, um botão 0,45 a 0,9, um palito de fósforo 1, uma chave 1,3, uma tesoura 3,3, uma colher 4, uma régua quebrada 5.
- **Eixos:** Y é para cima. A frente da peça olha para +Z. A base fica em y = 0 e a peça fica centrada em x = z = 0.
- **Câmera do jogo:** olha de cima, uns 40°, a 28 u de distância. Ali 1 u ocupa 72 pixels. Detalhe menor que 0,03 u some. Telhado e topo das coisas aparecem mais que a fachada.
- **Estilo:** maquete de stop-motion feita à mão por gnomos, com objeto humano perdido: massa de modelar, feltro, couro, madeira, lata. Cor terrosa e quente, com um ou dois acentos vivos por peça.

## O que faz uma peça parecer feita à mão

1. **Nada é reto, igual nem liso.** Cada peça repetida ganha giro de 2° a 4° e tamanho com variação de 3% a 6%. Use `tabua`, `tora`, `galho`, `telha`: já saem tortas.
2. **Toda quina é redonda.** Bisel de 0,03 a 0,08 u pega um fio de luz.
3. **Até 5 materiais, em 70 / 20 / 10.** Um manda, um acompanha, o resto é tempero.
4. **Conte uma história.** Um remendo, um prego torto, um botão no lugar da porca, musgo no lado da sombra, uma bota esquecida. De 3 a 6 detalhes bem escolhidos valem mais que 30 iguais.
5. **Costura grande:** ponto de 0,14 a 0,18 u, vão de 0,07. Menor que isso vira chuvisco.
6. **Silhueta primeiro.** Se a sombra preta da peça não diz o que ela é, nenhum detalhe salva.
7. **Encoste de verdade.** Peça atravessa um pouco a vizinha (0,02 a 0,05 u). Nada flutua, nada encosta só por um fio.

## Ciclo de trabalho

1. Abra as imagens de referência e escreva, em comentário curto no topo do módulo, a ficha da peça: medidas, materiais, três detalhes que contam história.
2. Faça os volumes grandes, sem detalhe. Fotografe. Acerte silhueta e proporção com o boneco de 1 u que aparece ao lado.
3. Junte o detalhe médio (tábuas, telhas, costura) e o pequeno (prego, musgo, remendo). Fotografe a cada etapa.
4. Olhe a foto como quem procura erro. Corrija. Repita pelo menos três vezes.
5. Só pare quando a inspeção não acusar nada e a peça estiver tão boa quanto a referência.

```powershell
cargo run -q -p casas --example ver_casas                 # lista os nomes
cargo run -q -p casas --example ver_casas -- bota         # prancha: frente, costas, câmera do jogo, noite
cargo run -q -p casas --example ver_casas -- bota --perto 0.5,2,1.4 --dist 5 --giro 20 --inclina 12 --hora 16
cargo run -q -p casas --example ver_casas -- todos        # uma prancha pequena por modelo
```

As fotos saem na pasta de compilação, em `fotos\<nome>.png` (o endereço aparece no terminal). Opções: `--giro` (graus em volta), `--inclina`, `--dist`, `--hora` (0 a 24; de noite as luzes acendem), `--girar` (graus das partes móveis), `--fov`, `--sem-regua`, `--prefixo`.

## Contrato do modelo

```rust
use forja::prelude::*;

pub const CATALOGO: &[(&str, fn() -> Modelo)] = &[("mesa", mesa)];

/// Mesa de carretel com toalha remendada. 1,2 u de largura, 0,6 de altura.
pub fn mesa() -> Modelo {
    let pe = cilindro(0.28, 0.55, 0.04, 20).pintar(Mat::Madeira, cor::MADEIRA);
    let tampo = cilindro(0.6, 0.10, 0.04, 28).mover(0.0, 0.52, 0.0).pintar(Mat::Madeira, cor::MADEIRA_CLARA);
    Modelo::novo("mesa", juntar([pe, tampo]).tremer(0.012, 1.5, 7))
        .ponto("posto1", vec3(0.0, 0.0, 1.0), 180.0) // onde o gnomo fica, e para onde olha
        .ocupa(0.0, 0.0, 0.65) // chão ocupado: círculo x, z, raio
        .acabar(0.25, 0.9) // sempre o último passo: refina e assa a sombra de contato
}
```

- `parte(nome, malha, pivô, eixo)`: peça que se mexe. A malha é feita em volta da origem; o pivô diz onde ela entra.
- `luz(ponto, cor, raio, força, tremula)`: só acende quando o jogo manda. Lampião: raio 6, força 3. Janela: raio 3, força 1,5. Vidro e chama usam `.brilhar(1.0)`.
- `ponto(nome, posição, giro)`: `posto1`, `posto2` (trabalho), `cama1` (cochilo), `porta`, `entrega`, `esconde`, `fumaca`. Giro 0 olha para +Z, 90 olha para +X.
- `acabar(aresta, raio)`: `aresta` é o maior triângulo (0,2 a 0,4), `raio` é o alcance da sombra de contato (0,6 a 1,5).
- Triângulos na versão cheia: peça principal até 60 mil, construção até 35 mil, móvel até 8 mil, miudeza até 2 mil. As versões simples saem sozinhas.

## Ferramentas

**Formas** (`formas.rs`): `caixa(x,y,z,bisel)`, `cilindro(r,h,bisel,lados)`, `cone`, `esfera(r,n)`, `elipsoide(rx,ry,rz,n)`, `capsula(a,b,r,lados)`, `disco(r,lados)`, `rosca(r,g,nr,ng)`, `tubo(&pontos, |t| raio, lados, Ponta)`, `torno(&perfil, lados, vivo)`, `chapa(&contorno, &furos, esp, bisel)`, `superficie(nu, nv, |u,v| ponto)`, `folha(comp,larg,dobra,queda,nu)`. Linhas: `curva`, `reamostrar`, `pendurada`, `circulo`, `contorno`, `arredondar`. `olhar(normal, cima)` devolve o giro que põe uma peça do plano XY de frente para `normal`.

**Barro** (`barro.rs`): escultura que funde volumes. `esfera`, `elipsoide`, `toco`, `caixa`, `rosca`, `pastilha`, `tubo`, `livre`; cada um aceita `.fundir(k)`, `.cavar()`, `.cor(c)`, `.graus(x,y,z)`, `.osso(o)`. Depois `pinta(centro, raio, cor, força)`, `amassar(amp, freq, semente)` e `esculpir(célula)`. Use para bota, raiz, monte, rosto. Se passar do orçamento, `simplificar(alvo, erro)`.

**Detalhes** (`detalhe.rs`): `tabua`, `tora`, `galho`, `escada`, `telha`, `escamas`, `pedra`, `cogumelo`, `janela`, `porta`, `prego`, `botao`, `engrenagem`, `corda`, `amarracao`, `laco`, `fivela`, `ponto`, `costura`, `remendo`, `espalhar`, `musgo_em`. Para grudar remendo ou costura em parede curva: `peca.grudar_em(&Arvore::nova(&parede), direção, alcance, folga)`.

**Malha** (`malha.rs`): `com`, `juntar`, `mover`, `girar_x/y/z` (graus), `escalar`, `espelhada_x`, `repetir_em_volta`, `apontar_y`, `pintar(material, cor)`, `tingir(|v| fator)`, `cada(|v| …)`, `tremer(amp, freq, semente)`, `deformar`, `dobrar`, `torcer`, `afinar`, `refinar`, `dois_lados`, `normais(graus)`, `brilhar`, `vento`, `triplanar`, `escala_uv`, `trocar_uv`.

**Materiais** (`Mat`): Barro, Pele, Feltro, Trico, Couro, Jeans, Linho, Madeira, MadeiraVelha, MadeiraPintada, Corte (topo de tora, UV 0 a 1), Casca, Pedra, Musgo, Terra, Folhico, Relva, Lodo, Metal, Ferrugem, Papel, Corda, Palha, Cogumelo, Barba, Louca, Folha (UV 0 a 1), Cera. A cor da peça multiplica a textura. Nos que têm veio, ele corre em U.

**Cores** (`cor.rs`): a paleta da vila. Invente outra com `cor::hex(0xRRGGBB)` e varie com `cor::variar(c, &mut dado, 0.1)`.

**Sorte com semente:** `Dado::novo(7)`; `d.f()` 0 a 1, `d.mm(x)` de −x a x, `d.entre(a, b)`, `d.escolhe(&lista)`, `d.chance(p)`.

## Defeitos que mais aparecem

| Defeito | Causa comum | Conserto |
|---|---|---|
| Peça flutuando | conta de posição sem conferir | `inspecionar` acusa peça solta; use `Arvore::acertar` para achar a superfície |
| Lado preto ou furado | triângulo do avesso | `virar()` na superfície ou `dois_lados()` em pano e folha |
| Textura esticada | `escalar` muito diferente por eixo | `triplanar()` ou faça a peça já na medida |
| Cara de computador | tudo alinhado e do mesmo tamanho | giro e tamanho sorteados; `tremer` |
| Peça de plástico | uma cor só, sem sujeira | `tingir` pela altura e pela normal; segunda cor nas quinas |
| Chuvisco de longe | detalhe menor que 0,03 u | engrosse ou tire |
| Escura demais | cor de base abaixo de 0x303030 | clareie; a luz do jogo já escurece as frestas |
