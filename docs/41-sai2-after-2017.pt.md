# O que o SAI 2 ganhou depois de 2017: análise e plano

[English](41-sai2-after-2017.en.md) | [Русский](41-sai2-after-2017.md) | [Українська](41-sai2-after-2017.uk.md) | [Deutsch](41-sai2-after-2017.de.md) | [Français](41-sai2-after-2017.fr.md) | [Español](41-sai2-after-2017.es.md) | **Português** | [日本語](41-sai2-after-2017.ja.md) | [中文](41-sai2-after-2017.zh.md) | [한국어](41-sai2-after-2017.ko.md)

Reunido em 21.10.2026. O usuário desenha na build 2017-01-19; o novo das builds mais recentes —
« só depois ». Este documento é um plano: o trabalho segue seus passos, cada passo é uma versão
própria.

## Fontes

| Fonte | O que dá |
|---|---|
| Histórico de alterações das builds oficiais (`history.txt` 2026-07-02b e Alpha 2026-10-11) | o que apareceu e quando, nas palavras do autor |
| Builds oficiais 2026-07-02b e Alpha 2026-10-11 (do site, `~/codex/refs/sai-official/builds/`) | verificação ao vivo: sem licença funciona tudo menos abrir e salvar arquivos; o resultado é capturado pela área de transferência (imagem) |
| Inscrições e nomes dos parâmetros nessas builds | a composição dos parâmetros de cada ferramenta |
| Análise própria da oficial 2026-07-02b no Ghidra (`~/.claude/skills/ghidra-re`), se precisar de uma fórmula | só entender, escrever — o próprio |

Regras (repositório público): nos documentos e no código não há endereços do SAI, nem seu código,
nem capturas; a parte sob licença não é analisada; a verificação ao vivo — só com as builds
oficiais, tela oculta, prefixo Wine próprio.

## Verificado ao vivo (21.10.2026)

- **Builds.** 2026-07-02b: na lista de ferramentas criáveis — caneta de efeitos, dispersão,
  desfoque, esfumaçado, balde de tinta, gradiente; grupos « Basic / Binary / Artistic (óleo,
  guache, giz) / Ver.1 Like (entre eles Canvas + Acrylic, Paper + Acrylic, Crayon) ». **«
  Preenchimento de laço » não está nela — só está na Alpha 2026-10-11.** **« Liquify » não está em
  nenhuma** (só o nome por dentro) — o ponto 6 vai para o fim.
- Na Alpha, a transformação tem modos novos **Lattice** e **Mesh** (divisão de malha 2×2…,
  sobreposição « Overwrite / Blend ») — deformação por malha; pode-se tomar em vez do « Liquify ».
- **Preenchimento de laço (Alpha):** contorno — à mão / por polígono / ambos; suavização da borda;
  « Selecionar área fechada » — transparente / transparente com tolerância / cor semelhante /
  opaca, « Faixa de transparência », « Reduzir lacunas », **« Tolerância de vãos », px**, origem —
  camada atual / indicada / toda a imagem, « Largura de extensão », px, « Não tocar o preenchido »,
  « Através da seleção ». Sem área fechada — preenche simplesmente o contornado (borda suavizada de
  1 px). Com ela — preenche só as áreas **que não tocam a borda do contorno**: uma argola com uma
  ruptura de 52 px na tolerância 0 não foi preenchida de todo, na tolerância 60 o interior se
  preencheu, a ruptura foi fechada com **um segmento reto entre as extremidades da linha**, o
  preenchimento chega à borda externa da linha.
- Janela « Nova tela » (Alpha): modelos (mudar, adicionar), « Modo de cor » (RGB e outros).
- Sobre os parâmetros do pincel — uma amostra de traço (confirma o ponto 8).
- **Desfoque (1.0.41):** o mesmo desfoque da aquarela, mas sem tinta; a marca é 0,93 do tamanho,
  largura 50 % — 0,88 do seu tamanho; perfis a 50 e 100 px — até 4–7 níveis no meio, até 16 perto
  da borda.
- **Esfumaçado (1.0.42):** no SAI — deslocamento de pixels ao longo do percurso do pincel (a faixa
  desliza no meio do traço ~½ do caminho percorrido, ~¼ a 10 px do meio, quase nada na borda) com
  esfumaçado. Aqui — modelo « deslocamento sob a marca de uma fração do passo + reserva que
  acompanha o pincel » (0,87 do tamanho; 0,83 / 0,22 / 0,7), escolhido por busca; até ~30 níveis
  perto da borda da mancha. « Tingimento » não verificado.
- **Simetria circular:** « divisão » N com « Simetria linear » — N eixos e 2N cópias, sem ela N
  rotações; o primeiro eixo é a vertical pelo centro.
- **Dispersão (Scatter):** por padrão 50 px, tamanho mín. 50 %, dureza 100 %, passo 25 %, forma —
  círculo simples, uma forma por passo. Folha de 8 traços com mouse (tamanho 10, passo 201 %):
  « Dispersão » S — deslocamento transversal ao traço uniformemente até ±S·tamanho (em 201 % —
  ±20 px, σ 11,5–11,8); « Em todas as direções » — também longitudinalmente, de forma independente
  (quadrado); « Por Gauss » em 99 % — σ 4,4 (≈ 0,44·S, bordas até ±1,3·S); dispersão de tamanho
  100 % — fator 1 − u (diâmetro médio por tinta 4,0 de 8,5); número 2 com dispersão 100 % — em
  média 1,5 formas, em 1 a dispersão não age; dispersão de tom 100 % — por todo o círculo, de
  brilho 100 % — ±100 % com corte (metade das formas brancas fica branca). Modo « Ângulo
  conforme »: nenhum / auto / direção da caneta.
- **Caneta de efeitos:** modo da lista de modos de camada; « Multiplicar » com vermelho (252, 0, 0)
  sobre o mesmo — 249, sobre transparente — cor ordinária. Aqui — fórmula do modo de camada com a
  cobertura do traço como opacidade.
- **Deformação por malha (Alpha 2026-10-11):** na transformação — « Grade » e « Malha », « divisão
  » 2×2, 3×3, 4×4, 5×5 ou própria, « sobreposição » por cima / misturar. « Grade » — as linhas
  entre os nós são retas, a imagem não chega ao nó: em 2×2 o deslocamento do nó central de (60, 40)
  leva o centro da imagem exatamente de (15, 10), ou seja ¼ — é uma spline quadrática pelos nós; em
  3×3 a imagem segue o nó ~0,4–0,5 e se atenua para as bordas distantes (aqui — spline B quadrática
  com extremos fixos dos deslocamentos dos nós, a poucos pixels de diferença). « Malha » — linhas
  através dos nós, a imagem passa pelo nó (aqui — spline Catmull-Rom sobre os deslocamentos dos
  nós; o SAI parece dividir os segmentos pelo comprimento das cordas — as metades esquerda e direita
  não curvam igual, aqui simetricamente).
- **Aba Binary (2026-07-02b):** « BinPen », « PixArt Pen », « Eraser », « SelPen », « SelErs »,
  « Bucket » binárias. Na caneta de pixels — 1 px, tamanho mín. 0 %, « Opacity » 255, algoritmo
  « Simple (sem pressão) », conta-gotas « Normal / Layer ARGB »; na borracha binária — 50 px,
  « Simple ». Os pontos da caneta de pixels nos tamanhos 1…20 — um círculo de pontos cujos centros
  estão dentro do círculo do tamanho, o tamanho arredondado para inteiro (2,3 → 2, 2,6 → 3,
  3,5 → 4; 9 → 69 pontos, 20 → 316) — coincide com a nossa caneta binária ponto a ponto. O
  conta-gotas « Layer ARGB » não está feito aqui.
- **Coisas do pincel (segundo as linhas do SAI 2024):** « Minimum Pressure for Brush Stroke » nos
  ajustes (« amortece a sensibilidade à subida de pressão »); « Anti-Hook » no « Diversos » do
  pincel (« comprimento dos ganchos cortados nas duas extremidades do traço », em pontos de tela);
  « Anti-Ripple for Flatten Brush » (« amortece a onda perto do pincel plano maior ») — verificado
  com o SAI 2026 ao vivo (1.4.0): a caixa está marcada por padrão; Aerógrafo 100 px do degrau mais
  plano, traço na diagonal — sem a caixa a borda larga de ~4 px ondula (dispersão ao longo do traço
  6 níveis de 240), com a caixa a borda é mais firme e quase plana (0,8). A nossa borda (máscara do
  traço perto do degrau mais duro desde 20 px) coincide com « ativado » a 1–2 níveis de diferença
  (dispersão 2,5), por isso não há caixa própria: desativada ela só devolveria a onda.
- **Modelos de tela e « memorizar ajustes »:** janela « Nova tela » do SAI 2026 — lista de modelos
  (« 512 × 512 - 72ppi » e outros) com os botões « mudar » e « adicionar »; nas ferramentas SAI
  2020+ — « Reserve Current Settings » / « Restore Reserved Settings » (aqui — no menu da célula de
  ferramenta, com desfazer do retorno).
- **Réguas (2017-11-24):** menu « Ruler » do SAI 2026 — Straight, Ellipse, Parallel Lines,
  Concentric Ellipse, Vanishing Point. Mostrar uma régua sob Wine não deu certo (erros « Windows
  function call failed »), então o comportamento — segundo o sentido dos nomes: paralelas — o traço
  vai reto paralelo à régua desde o ponto inicial, concêntricas — segundo uma elipse com o mesmo
  centro e a mesma forma pelo ponto inicial, ponto de fuga — segundo um raio até o ponto. Comparar
  num Windows real.
- **Gerenciador de recursos (segundo as linhas do SAI 2024):** « Asset Manager » — jogos de
  amostras, esboços, papel da camada, formas de pincel, formas de dispersão, texturas de pincel,
  ferramentas próprias para camadas; grupos com « [ Unorganized ] »; recurso novo — « Black on
  White BG », « White on Black BG », « Layer Image (A only) », « Layer Image (ARGB) ». Aqui — tudo
  salvo as ferramentas próprias por tipos de camada; ARGB — desde 1.4.0 (a marca deposita as
  próprias cores).
- **Coisas 2026 (ponto 13):** feita a suavização no laço, a conversão da tela em tons de cinza com
  aviso, a lista de telas no menu « Exibir », esvaziar « Recentes »; o modo de operação de seleção
  já estava na barra. « Reduzir lacunas nas pontas » na varinha e no preenchimento feito na 1.4.0
  segundo a verificação ao vivo: funciona com a « Tolerância de vãos » e completa as pontas das
  linhas que estreitam.
- **Passo de controle (ponto 1) feito.** A folha de lápis (5 durezas × tamanhos 1–100, traço 20,
  densidade 100, mouse) na 2026-07-02b contra a mesma folha 2017: nas durezas médias as marcas de
  2026 levam 20–35 % menos tinta e são 10–15 % menores de diâmetro (degrau 50 %); os traços 20 px
  são quase os mesmos (21 = 21 px, o mais macio 23 contra 27). A lista de tamanhos é outra:
  1 → 1,5 → 2 → 2,3 → 2,6 → 3 (em 2017: 1 → 1,3 → 1,6 → 2 → 2,5 → 3). Conclusão: as ferramentas
  novas se medem em relação ao traço 2026; os pincéis existentes não tocam. A folha é guardada fora
  do repositório.
- Cuidado: um prefixo Wine novo aponta para os verdadeiros « Documentos » do usuário — as referências
  são substituídas por pastas próprias logo depois de criar o prefixo.

## Grandes restrições

1. **Os arquivos devem continuar abrindo no SAI 2017.** O novo não se escreve nos blocos próprios do
   SAI. Em 2026 a régua simétrica é um tipo de camada à parte, os traços binários da camada de
   traço — por dentro do `liwk`; nenhum dos dois se escreve assim. As ferramentas — nos ajustes e
   `.gsbrush`; o estado do desenho — nos seus próprios blocos (como `gs3d`/`gs3a` da camada 3D,
   verificado no SAI do usuário).
2. **O motor de pincéis 2026 não é o de 2017.** Foi reajustado (valores padrão « Pincéis »
   2026-07-12, estreitamento de pincéis Ver.1 2026-09-20 e outros). As ferramentas novas — **tipos
   à parte**; as existentes (lápis, pincel, aquarela, marcador…), verificadas contra 2017, não
   mudam. Antes de toda verificação — passo de controle: os mesmos traços de lápis, de pincel e de
   aquarela na 2026-07-02b contra as nossas folhas 2017; as ferramentas novas se medem em relação ao
   traço base 2026.
3. **A verificação — por roteiro, não por cliques.** As folhas de teste são desenhadas com a caneta
   virtual (`crates/virtual-tablet`), o resultado é obtido da área de transferência; as capturas —
   só para as janelas e os valores padrão.

## O que já há

| O quê | Onde aqui | Estado |
|---|---|---|
| Caneta binária (2016) | `crates/paint-brush/src/lib.rs:100` | presente |
| Caneta e borracha de seleção (2020) | `crates/paint-brush/src/lib.rs:103` | presente |
| Corte de seleções Alt+Shift (2019-07-28) | `crates/paint-core/src/selection.rs:17` | presente |
| Histórico de cores (2020-01-07) | `crates/paint-app/src/main.rs:1142` | presente |
| Esboço (2017-08-15) | `crates/paint-app/src/main.rs:590` | presente |
| Modos Linear Burn/Dodge/Light | `crates/paint-core/src/blend.rs:18` | presente |
| Shift + pressão — reta desde o fim do traço anterior | `crates/paint-app/src/main.rs:4167` | presente; Shift **após** o início do traço (2026-09-15) — não |
| Simetria | `crates/paint-app/src/main.rs:1361`, `crates/paint-core/src/stroke.rs:14` | só 2 eixos pelo meio; no SAI — linha/ponto, até 20 partes |
| Réguas | `crates/paint-app/src/ruler.rs:28` | reta, elipse, perspectiva; linhas paralelas, elipses concêntricas, ponto de fuga — não |
| Restauração após falha, histórico em disco | presente | presente |
| Corte dos « ganchos » | `crates/paint-core/src/vectorize.rs:127` | só constante, na caneta de traço; o ajuste (2018-04-28) não |
| Amostra de traço | só na oficina (`paint-studio`) | não no programa (no SAI desde 2018-09-17) |
| Desfoque | filtro `crates/paint-core/src/filters.rs:219`, desfoque da aquarela | a ferramenta « Desfoque » não existe |
| Mistura sem tinta com pressão fraca | `crates/paint-core/src/mix.rs:331` | base para o « Esfumaçado » |
| Modelos de tamanhos de tela (2018-04-28) | janela « Nova tela » — só largura e altura | não |

## O que falta: análise ponto por ponto

Para cada um: o que o SAI faz (data segundo o histórico), o que temos, como fazer, onde se guarda, o
que medir, aceitação, custo (D ≈ um dia de trabalho, aproximadamente).

### 1. Preenchimento de laço (Lasso Fill)
- SAI: contornar uma área — ela é preenchida de cor (mencionado no histórico de alterações
  2026-08-13; cria-se como ferramenta). **Primeiro verificar** na 2026-07-02b que dá para criá-la e
  que ajustes ela tem.
- Aqui: o laço de seleção e o preenchimento existem — unir: contorno do laço → máscara → preenchimento
  com borda.
- Armazenamento: a ferramenta nos ajustes. Medir: a borda (suavização), o preenchimento sobre
  transparente.
- Aceitação: a folha de teste coincide com o SAI 2026 na borda (±2/255). Custo: 1 D.

### 2. Ferramenta « Desfoque » (Blur, 2020-01-07)
- SAI: um pincel que desfoque embaixo; parâmetros « Força do desfoque conforme a pressão »,
  « Largura do desfoque ».
- Aqui: o desfoque da aquarela (`blur_pressure`) e o filtro gaussiano — tomar como base.
- Armazenamento: tipo de ferramenta novo no `.gsbrush` (versão de formato +1). Medir: o perfil de
  desfoque de um degrau a diferentes pressões e larguras. Aceitação: perfil ±3/255. Custo: 2 D.

### 3. « Esfumaçado » (Smudge, 2017-11-22)
- SAI: arrasta a tinta da tela; parâmetros « Tingimento » e « Pressão sem tinta » (faixa de pressão
  onde só esfumaça).
- Aqui: a mistura no `mix.rs` (já há « pressão fraca — só esfumaça »).
- Armazenamento: tipo novo no `.gsbrush`. Medir: um traço através de bandas de cor a 3 pressões.
- Aceitação: o comprimento da « cauda » e a cor ±5/255. Custo: 2–3 D.

### 4. Simetria: linha e ponto, até 20 partes (2019-07-28)
- SAI: régua de simetria — centro e ângulo, em espelho conforme a linha ou por rotação em torno do
  ponto, 2–20 partes; age sobre todos os pincéis (desde 2024-02-22 — também sobre curvas, retas).
- Aqui: dois eixos pelo meio da tela (`Mirror`).
- Como: generalizar o `Mirror` para « centro, ângulo, N, espelho sim/não »; puxadores na tela como
  na régua.
- Armazenamento: no seu próprio bloco de desenho (o SAI 2017 não o vê); **não** como camada do SAI.
  Medir: só a geometria (rotação/reflexo dos pontos). Aceitação: 20 partes, as marcas coincidem com
  a rotação a 0,5 px de diferença; o modo sem costuras não quebra. Custo: 2 D.

### 5. Pincel de dispersão (Scattering, 2018-09-17 e 2019-05-18) e caneta de efeitos (Effect Pen, 2019-05-18)
- SAI: um pincel de dispersão próprio — as formas se dispersam ao redor do traço; parâmetros:
  tamanho e dispersão do tamanho, ângulo e a sua dispersão, proporção de lados e dispersão, número
  por vez e a sua dispersão, passo, densidade, dureza, difusão, « por Gauss », « em todas as
  direções », coordenadas inteiras, dispersão de tom, de saturação, de brilho e « cor principal →
  cor de fundo », « a cada forma ou ao traço », modo de sobreposição como modo de desenho. A caneta
  de efeitos — o traço se sobrepõe segundo o modo da camada.
- Aqui: as formas-imagem (`Tip`), a dinâmica com acaso, os modos de sobreposição — a base está.
- Armazenamento: tipos novos no `.gsbrush`; parâmetros — segundo os nomes do SAI. Medir: a
  distribuição (centenas de marcas na folha, histogramas das distâncias e dos ângulos), as
  dispersões de cor.
- Aceitação: as distribuições coincidem pela média e pela dispersão (±10 %); a caneta de efeitos —
  pixel a pixel com os modos ±3/255. Custo: 4–5 D.

### 6. « Liquify » (Liquify)
- No histórico de alterações **não há** nada de novo; só o nome da ferramenta. **Primeiro passo** —
  verificar na 2026-07-02b se ela se cria e que modos tem. Se estiver oculta ou não pronta — o ponto
  desce para o fim; não prometemos modos enquanto não os virmos.
- Como (se houver): grade de deslocamentos, pincel « empurrar / girar / pressionar / inflar /
  restaurar » — segundo o que der no SAI; pré-visualização sem gravar no histórico, o resultado — um
  só passo.
- Custo: 3–4 D após a verificação.

### 7. Caneta de pixels e borrachas binárias, caneta e borracha de seleção (2020-01-07)
- SAI: « Caneta de pixels » (antes « Caneta binária »), borracha binária, caneta e borracha binárias
  de seleção — sem suavização, exatamente ao pixel.
- Aqui: a caneta binária está; o resto — os mesmos tipos com forma binária.
- Armazenamento: `.gsbrush`. Medir: as formas dos tamanhos pequenos 1–10 px. Aceitação: pixel a
  pixel. Custo: 1–2 D.

### 8. Coisas do pincel
- Pressão mínima para o traço (com um círculo do tamanho mínimo, 2024-08-14), ajuste do corte dos
  ganchos na caneta de traço (2018-04-28), « Anti-ondulação » nos pincéis planos grandes
  (2017-11-22), Shift após o início do traço — em reta conforme horizontal/vertical (2026-09-15),
  amostra de traço no programa mesmo (2018-09-17).
- Armazenamento: ajustes e `.gsbrush`. Aceitação — em cada um um teste à parte. Custo: 2–3 D.

### 9. Modelos de tamanhos de tela (2018-04-28), memorizar e voltar aos ajustes da ferramenta
(2020-01-07)
- Janela « Nova tela »: lista de modelos (adicionar, mudar, apagar, ordem); na ferramenta —
  « memorizar » e « voltar » (com desfazer do retorno).
- Armazenamento: ajustes do programa. Custo: 1–2 D.

### 10. Réguas: linhas paralelas, elipses concêntricas, ponto de fuga (2017-11-24)
- Acrescentar três tipos no `ruler.rs`; edição com puxadores como nas existentes.
- Armazenamento: no bloco próprio (as réguas do SAI 2026 — camadas, não se escrevem). Custo: 2 D.

### 11. Grupos e « Gerenciador de recursos » (2020-01-07), jogos de amostras de cor
- Grupos para ferramentas, formas, texturas, amostras, esboços; uma janela para a ordem e mover.
- Armazenamento: ajustes. Custo: 3 D. Menos útil — mais tarde.

### 12. Ferramentas binárias da camada de traço (2020-01-07)
- Caneta, borracha, curva, espessura para traços binários. No arquivo SAI 2026 elas estão por dentro
  do `liwk` — o SAI 2017 provavelmente não lê essa camada. Fazer só se os traços se guardam aqui à
  parte, e o `liwk` recebe um compatível. Último ponto.

### 13. De 2026 — segundo as forças
- Varinha e preenchimento: « Reduzir lacunas » nas pontas (2026-08-31); modo de operação de seleção
  nos ajustes da ferramenta (2026-07-27); estabilizador no laço (2026-10-11); conversão da imagem
  em tons de cinza com aviso; lista de tipos no menu « Exibir »; esvaziar « Recentes ».

### Não fazemos
- Transferência dos ajustes desde o SAI Ver.1, modo tablet « como Ver.1 » (WinTab), repartição sobre
  os núcleos P da Intel — aqui isso não toca o desenho (temos entrada de caneta própria e pool de
  threads próprio).

## Ordem dos trabalhos

Primeiro o que se usa diariamente e que não toca os arquivos e se verifica facilmente. Por isso os
pontos baratos e frequentes vão antes da dispersão, do « Liquify » e das réguas prometidos antes:

1. Passo de controle: os traços base 2026-07-02b contra as folhas 2017 (sem isso não calibrar).
2. Preenchimento de laço — após verificar que a ferramenta está.
3. Desfoque.
4. Esfumaçado.
5. Simetria com linha e ponto até 20 partes.
6. Pincel de dispersão e caneta de efeitos.
7. « Liquify » — após verificar que a ferramenta está e que modos.
8. Caneta de pixels e borrachas binárias.
9. Coisas do pincel (pressão mínima, ganchos, anti-ondulação, Shift após o início, amostra de
   traço).
10. Modelos de tela; memorizar/voltar aos ajustes da ferramenta.
11. Réguas novas.
12. Grupos e gerenciador de recursos.
13. Coisas 2026.
14. Contorno binário — se achar um armazenamento compatível.

## Em cada ferramenta de desenho — verificar na entrega

- Histórico (um traço — um passo) e registro de gravação do processo.
- Simetria, modo sem costuras, estabilizador, réguas.
- Proibido nas camadas 3D, de traço, de figuras, de texto.
- Traduções para 9 idiomas; manual ru/en; roteiro ru/en.
- Linha na autoverificação (`--self-test`) — para verificar no Windows.
- Salvar e ler `.gsbrush`, compatibilidade dos arquivos de pincéis antigos.
