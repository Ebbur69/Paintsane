# GrazySAI — Manual do usuário

[English](manual.en.md) | [Русский](manual.md) | [Українська](manual.uk.md) | [Deutsch](manual.de.md) | [Français](manual.fr.md) | [Español](manual.es.md) | **Português** | [日本語](manual.ja.md) | [中文](manual.zh.md) | [한국어](manual.ko.md)

O GrazySAI é um programa de pintura modelado a partir do PaintTool SAI 2: pincéis que misturam tinta com o canvas, camadas, seleções, réguas e canetas de mesa digitalizadora. Ele também faz mais: animação, deformação de marionete, camadas 3D e painéis que se encaixam como no Clip Studio. Roda em Windows e Linux (existem também builds para FreeBSD), abre e salva arquivos `.sai2` e lê arquivos `.sai` do PaintTool SAI 1.

Se você já pintou no SAI, a maior parte do que sabe está aqui: “como no SAI” no texto significa exatamente isso. Se não, sem problemas: “Os primeiros dez minutos” leva de um canvas vazio até uma imagem salva.

**Como usar este manual**

- **Acabei de instalar?** Leia “Instalação e execução” e “Os primeiros dez minutos”.
- **Precisa fazer algo específico?** Abra “Como faço…?": respostas curtas que apontam para os detalhes.
- **Quer os detalhes?** Os capítulos seguem a ordem de trabalho: janela → pincéis e cor → camadas → canvas e visualização → animação e 3D → arquivos → personalização.
- **Encontrou uma palavra desconhecida?** É explicada no “Glossário” no final.

“Camada → Nova camada” é um caminho de menu: o menu “Camada”, o item “Nova camada”. Atalhos são os mesmos em Windows e Linux; Ctrl é a tecla Ctrl.

**Sumário**

- [Instalação e execução](#chapter-1)
- [Os primeiros dez minutos](#chapter-2)
- [Como fazer?](#chapter-3)
- [A janela do programa](#chapter-4)
- [Mesa digitalizadora e caneta](#chapter-5)
- [Pincéis e ferramentas de desenho](#chapter-6)
- [Cor](#chapter-7)
- [Preenchimento e gradiente](#chapter-8)
- [Camadas de texto](#chapter-9)
- [Camadas](#chapter-10)
- [Seleção e movimentação](#chapter-11)
- [Tela e visualização](#chapter-12)
- [Réguas e simetria](#chapter-13)
- [Filtros](#chapter-14)
- [Animação e marionete](#chapter-15)
- [Camada 3D](#chapter-16)
- [Biblioteca de pincéis](#chapter-17)
- [Oficina de pincéis (GrazySAI Studio)](#chapter-18)
- [Plugins](#chapter-19)
- [Arquivos e formatos](#chapter-20)
- [Conversor (GrazySAI Convert)](#chapter-21)
- [Personalização](#chapter-22)
- [Glossário](#chapter-23)
- [Diferenças em relação ao SAI](#chapter-24)
- [Solução de problemas](#chapter-25)


<a id="chapter-1"></a>

## Instalação e execução

Builds prontas estão na página [Releases](https://github.com/grazyping/GrazySAI/releases).

- **Windows**: baixe `GrazySAI-…-windows-x86_64.zip`, extraia e execute `GrazySAI.exe`. Não é necessária instalação.
- **Linux**: baixe `GrazySAI-…-linux-x86_64.tar.gz`, extraia e execute `./GrazySAI` (você pode passar um arquivo: `./GrazySAI drawing.sai2`).

Windows 7, 8 e FreeBSD têm suas próprias builds na mesma página.

Um arquivo também pode ser aberto arrastando-o para cima da janela.

### Atualizações

Ao iniciar, o programa verifica o GitHub por uma versão mais recente. Se houver uma, “⬆ Versão … está disponível” aparece à direita da barra de menu. Clique nela para ver o que mudou e pressione “Baixar e instalar”: o programa baixa o arquivo, o verifica e substitui a versão antiga pela nova. A nova versão roda após um reinício (“Reiniciar agora” — uma vez que o canvas seja salvo). Se a atualização falhar (sem rede, sem permissão de escrita na pasta do programa), a janela oferece a página de lançamento para que você baixe manualmente.

A verificação ao iniciar pode ser desativada: “Ajuda → Verificar atualizações ao iniciar”. Para verificar manualmente — “Ajuda → Verificar atualizações…”. A página do projeto é “GitHub” à direita da barra de menu ou “Ajuda → GrazySAI no GitHub”. No Windows, isso requer Windows 10 (1803) ou posterior.

### Idioma

A interface é traduzida para 10 idiomas: English, Русский, Українська, Deutsch, Français, Español, Português (Brasil), 日本語, 简体中文, 한국어. No primeiro início, o GrazySAI usa o idioma do sistema (English se não estiver na lista). Para alterá-lo: “Janela → Idioma (Language)” — muda instantaneamente, sem reinício, e a escolha é lembrada. Japonês, Chinês e Coreano exigem uma fonte de sistema com caracteres CJK (sempre presente no Windows; o pacote Noto CJK no Linux).

<a id="chapter-2"></a>

## Os primeiros dez minutos

Uma breve lição: de um canvas vazio até um arquivo salvo. Tudo pode ser desfeito — **Ctrl+Z** desfaz um passo, **Ctrl+Y** traz de volta.

1. **Criar um canvas.** “Arquivo → Nova tela” (Ctrl+N): escolha um preset de tamanho, por exemplo 1200×900, e pressione OK. O canvas abre em uma aba abaixo da área de trabalho. No primeiro lançamento, um canvas vazio já está lá.
2. **Escolher um pincel.** Na grade de pincéis, na coluna de ferramentas ao lado do canvas, clique em **Lápis** para linhas ou **Pincel** para traços suaves e mistura de tinta. As teclas `[` e `]` ou o controle deslizante “tamanho” abaixo da grade alteram o tamanho; “Dureza” varia de borda suave a borda nítida.
3. **Escolher uma cor.** O anel da roda de cores é o matiz, o quadrado interno é a saturação (direita) e o brilho (cima). Uma cor já presente na imagem é capturada com **Alt + clique**.
4. **Pintar.** A pressão da caneta altera a espessura e a densidade. Um mouse também funciona: a pressão é então constante, e seu valor é exibido na barra de status. Para uma linha mais suave, ative o “Estabilizador” na barra superior (3 por padrão): a linha atrasa um pouco em relação à caneta, mas sai suave.
5. **Corrigir um erro.** Ctrl+Z; a **Borracha** é a tecla E. Se houver muitos erros, abra “Janela → Histórico” e clique no passo ao qual deseja voltar.
6. **Pintar em camadas separadas.** O botão “Nova camada” fica abaixo da lista de camadas à esquerda. Uma imagem em sua própria camada pode ser ocultada com o ícone de olho, tornada semitransparente (“opacidade”) e reordenada arrastando a camada na lista. O cadeado “Preservar opacidade” permite recolorir o que foi pintado sem deixar suas bordas.
7. **Preencher uma área.** A ferramenta **Preenchimento** (na coluna de ferramentas acima da grade de pincéis): clique em uma área fechada. Se a cor vazar através de lacunas no contorno, ative “Fechar lacunas” nas configurações da ferramenta.
8. **Mover a visualização.** Rolador do mouse — zoom no cursor; Espaço + arrastar (ou o botão central) — mover; Shift+PageUp e Shift+PageDown — girar em 15°; H — inverter. Apenas a exibição muda, não a imagem. Uma visualização invertida é uma maneira rápida de identificar desenhos tortos.
9. **Salvar.** Ctrl+S grava um arquivo `.sai2` com todas as camadas (o SAI 2 também o abre). Para mostrar ou enviar a imagem use “Arquivo → Exportar…” (PNG, JPEG, …); para Photoshop use “Salvar como” e escolha PSD.
10. **O que a seguir.** “Como fazer?” tem respostas prontas; “Camadas” cobre máscaras, recorte e efeitos; “Animação e marionete” e “Camada 3D” são o que o SAI não tem.

<a id="chapter-3"></a>

## Como fazer?

Respostas curtas para perguntas frequentes. Os detalhes estão nos capítulos indicados entre colchetes.

### Desenho

- **Preciso de uma linha reta.** Aumente o valor de “Estabilizador” na barra superior. O botão “Linha reta” ao lado dele desenha uma linha reta a partir do ponto onde você clica, e Shift pressionado durante um traço o leva estritamente horizontal ou verticalmente. Para linhas como régua use “Régua → Mostrar régua” (Ctrl+R). (“Pincéis e ferramentas de desenho”, “Réguas e simetria”)
- **Quero tintas que se misturem como as reais.** Selecione Pincel, Água ou Marcador e aumente os valores de “Mistura” e “Persistência” nas configurações do pincel. (“Pincéis e ferramentas de desenho”)
- **Preciso de uma cor de uma imagem.** Pressione Alt e clique para capturar uma cor do canvas. Coloque a amostra ao lado: “Janela → Imagem de referência…”, ou arraste a imagem para a janela enquanto segura Ctrl. (“Tela e visualização”)
- **Pinte de forma simétrica.** “Régua → Simetria”: espelhe horizontalmente, verticalmente, em ambos os eixos ou “Radial”. (“Réguas e simetria”)
- **Pinte uma textura contínua.** “Exibir → Modo contínuo (a tela se repete)”: o canvas se repete como azulejos e um traço que sai de uma borda retorna pelo lado oposto. (“Tela e visualização”)
- **Preencha áreas sob traços de linha.** O Balde com “Fechar lacunas”. Ou coloque manchas de cor nas áreas em uma nova camada e escolha “Camada → Colorir pelo traço”. Se a linha de arte estiver em uma camada separada, marque-a como “Fonte de seleção”. (“Preenchimento”, “Camadas”)

### Camadas e seleções

- **Experimente cores sem estragar a imagem.** Pinte em uma camada separada ou coloque “Camada → Nova camada de correção” acima. (“Camadas”)
- **Pinte dentro das linhas.** Ative o “Máscara de recorte” para a camada (ela aparece apenas dentro da camada abaixo) ou o cadeado de “Preservar opacidade”. (“Camadas”)
- **Oculte parte de uma camada sem apagar.** O botão “Nova máscara de camada” abaixo da lista de camadas: preto na máscara oculta, branco traz de volta. (“Camadas”)
- **Mova, gire ou estique uma parte.** Selecione-a (M — retângulo, L — laço, W — varinha), depois Ctrl+T; Enter aplica, Esc cancela. Para apenas movê-la, Ctrl + arrastar. (“Seleção e movimentação”)
- **Mova uma camada para cima ou para baixo.** Arraste-a na lista de camadas ou pressione Ctrl+`[` e Ctrl+`]`. (“Camadas”)

### Arquivos

- **Abra uma imagem do SAI.** Arraste o arquivo `.sai2` para a janela ou use “Arquivo → Abrir” (Ctrl+O). Camadas, modos, máscaras e curvas são mantidos. (“Arquivos e formatos”)
- **Entregue uma imagem ao Photoshop ou Krita.** “Arquivo → Salvar como” e escolha PSD (para Krita e GIMP, OpenRaster também funciona): camadas, pastas e modos são transferidos. (“Arquivos e formatos”)
- **Enviar uma imagem.** “Arquivo → Exportar…” → PNG, JPEG, WebP e outros (achatados). Um marca d'água — “Arquivo → Marca d’água…”. (“Arquivos e formatos”)
- **Converter vários arquivos de uma vez.** O programa GrazySAI Convert. (“Conversor”)
- **Recuperar o trabalho após um travamento.** Inicie o programa novamente: ele oferece restaurar a última cópia (uma cópia é escrita a cada 3 minutos se houveram edições). (“Configurações e recuperação”)
- **Mostrar ao cliente que eu pintei.** “Arquivo → Gravação do processo → Iniciar gravação”, depois “Exportar vídeo…”. (“Arquivos e formatos”)

### Outras possibilidades

- **Adicionar pincéis do Clip Studio, Krita, Photoshop, GIMP.** Arraste os arquivos dos pincéis para a janela — eles vão para a “Biblioteca de pincéis”. (“Biblioteca de pincéis”)
- **Criar meu próprio pincel.** Altere as configurações do pincel na grade; para salvá-lo como arquivo clique com o botão direito no pincel → “Salvar pincel…”. Para trabalhos detalhados e testes existe a oficina de pincéis. (“Pincéis e ferramentas de desenho”, “Oficina de pincéis”)
- **Criar uma animação GIF.** “Animação → Nova pasta de animação”, desenhe os quadros (cels), depois “Animação → Exportar animação”. (“Animação e marionete”)
- **Animar uma imagem sem redesenhar.** “Camada → Marionete (Puppet)…”: posicione os pinos e arraste. (“Animação e marionete”)
- **Pintar sobre a pose de uma figura.** “Camada → Nova camada 3D…”: carregue seu modelo, defina a pose, pinte sobre ele ou converta em linhas. (“Camada 3D”)
- **Organizar os painéis como no Clip Studio.** “Janela → Painéis encaixáveis”. (“A janela do programa”)
- **Atribuir uma tecla ou criar meus próprios botões.** “Janela → Atalhos de teclado…” e “Janela → Acesso rápido”; Ctrl+Shift+P localiza qualquer comando pelo nome. (“Personalização”)
- **Repetir um conjunto de ações.** “Janela → Ações automáticas…”: grave uma vez, reproduza com um botão. (“Personalização”)

<a id="chapter-4"></a>

## A janela do programa

A janela possui cinco partes:

- **O menu e a barra rápida** no topo. Abaixo do menu há botões para desfazer, seleção, zoom, rotação da visualização e espelhamento, “Estabilizador” e a régua.
- **A coluna esquerda**: o navegador (o canvas inteiro como uma cópia pequena), propriedades da camada (modo de mesclagem, opacidade, bloqueios, “Máscara de recorte”, “Fonte de seleção”), botões de camada e a lista de camadas com miniaturas.
- **A coluna de ferramentas** ao lado da tela: a roda de cores, abas de grupos de ferramentas, ferramentas comuns (seleção, laço, varinha, preenchimento, mover, zoom, mão, seletor de cor), as cores principal e de fundo, a grade de pincéis, uma prévia do traço e as configurações do pincel atual.
- **A tela** no centro, com abas das imagens abertas abaixo dela.
- **A barra de status** na parte inferior: mensagens, origem da pressão (caneta ou mouse), “Disco usado” (o disco que armazena o histórico de desfazer) e “Memória usada”.

Os painéis podem ser reorganizados: **Tab** esconde todos os painéis e deixa apenas a tela, “Janela → mostrar” ativa cada um separadamente, qualquer coluna pode mover-se para a direita (“Painéis de navegador e camadas à direita”, “Painéis de cor e ferramentas à direita”), e “Painéis encaixáveis” (abaixo) permite organizá-los como desejar.

### Navegador

O **navegador**, como no SAI: a tela inteira como uma cópia pequena, uma moldura escura para o que a janela mostra, com uma linha do seu centro até o topo da visualização (gira com a visualização). Arrastar de qualquer ponto move a visualização pela mesma quantidade; um clique não pula a visualização.

### Ferramentas comuns

As ferramentas comuns — seleção, laço, varinha, preenchimento, mover, zoom, mão, seletor de cor — ficam acima da grade de pincéis. Cada uma tem seus próprios botões no painel. Seleção tem o modo (substituir, adicionar, subtrair, interseção; Shift e Alt ainda funcionam), “Todos”, “Desmarcar”, “Inverter”; Mover tem inversão e rotação de camada; Zoom, Mão e Rotate têm zoom, “Ajustar à janela”, rotação, inversão e reset da posição.

### Painéis flutuantes e encaixáveis

“Janela → Painéis separados” (como no SAI): ferramentas, cor, camadas ou navegador — cada painel em sua própria janela que pode ir para outro monitor; fechar essa janela coloca o painel de volta.

“Janela → Painéis anexáveis” oferece um layout estilo Clip Studio: o navegador, as camadas, a cor, as ferramentas, a linha do tempo e o próprio canvas tornam-se abas. Arraste uma aba e o local onde ela aterrissará acenderá — uma borda de outro painel, uma aba ao lado ou uma janela flutuante sobre o canvas (solte longe dos marcadores). O “X” em uma aba esconde o painel, como “Janela → Mostrar”. O layout e as posições da janela flutuante são lembrados e salvos em workspaces; “Redefinir layout dos painéis” traz de volta as colunas do SAI. Com a opção desligada, os painéis permanecem em duas colunas como no SAI.

### Histórico e tema escuro

“Janela → Histórico” lista os passos: clique em um passo para retornar a imagem ao estado após ele (os passos desfeitos aparecem em cinza e também podem ser clicados); “Estado inicial” volta ao início.

O menu “Janela” tem “Tema escuro”: painéis e menus escuros; o canvas, o papel e as cores do desenho permanecem inalterados.

### Outros comandos dos menus Janela e Exibir

As teclas de atalho nos itens de menu e nos tooltips podem ser ocultadas: “Janela → Mostrar atalhos de teclado”.

O menu “Janela”, como no SAI: escala da interface (100–200%), o painel de cor e ferramentas e o navegador e painel de camadas à direita ou esquerda, tela cheia (F11, Shift+Tab), “Mostrar todos os painéis” (Tab deixa apenas o canvas), “mostrar” para cada painel separadamente (navegador, camadas, cor, ferramentas, barra rápida, abas de visualização, barra de status), cursor de ponto para pincéis, círculo de tamanho do pincel. O painel de cor tem um **rascunho** (último botão): pinte nele com o pincel atual (com pressão do stylus, em pixels de tela) para misturar uma cor; Alt + clique ou clique direito seleciona uma cor, “×” limpa. O menu “Exibir”: rotacionar e espelhar a visualização, “Redefinir posição da vista” (Home), “Redefinir ângulo da vista” (Shift+Home), 100% (Ctrl+Alt+0). Porcentagens de zoom, como no SAI, são em pixels de tela: com escala do Windows em 125–150%, 100% mostra um pixel da imagem por pixel de tela, sem desfoque.

<a id="chapter-5"></a>

## Mesa digitalizadora e caneta

- **Windows**: a caneta é processada via Windows Ink (ative-a no driver; para XPPen — “Windows Ink”). WinTab pode ser ativado para pressão, inclinação e rotação: “Configurações → Windows: caneta via WinTab” (uma nova opção, não marcada com uma mesa real; se não houver pressão, desative-a).
- **Linux**: pressão, inclinação e rotação são lidas diretamente (XInput 2), sem necessidade de configuração.
- Inclinação e rotação da caneta são entradas de dinâmica do pincel (“Inclinação da caneta”, “Direção da inclinação”, “Rotação da caneta”). Marcas, drivers e modelos compatíveis — `docs/42-tablets.pt.md`.
- A extremidade traseira da caneta funciona como borracha.
- Os botões da caneta correspondem aos botões do meio e direito do mouse: “Opções → Botão inferior da caneta / Botão superior da caneta” — mão, seletor, paleta no cursor, desfazer ou nada. As teclas expressas da mesa são convertidas em teclas de teclado pelo driver — atribua atalhos do GrazySAI a elas no driver.
- A barra de status na parte inferior indica a origem atual da pressão (“caneta” ou “mouse”) e seu valor.

<a id="chapter-6"></a>

## Pincéis e ferramentas de desenho

Todos os pincéis estão na **grade** na coluna de ferramentas. Selecione uma célula: as configurações desse pincel aparecem abaixo, e acima delas uma prévia do traço que se atualiza conforme as alterações. Abaixo segue o significado de cada configuração, depois os pincéis especiais (espalhar, pixel pen, smudge, blur).

Na grade: **Lápis**, **Aerógrafo**, **Pincel**, **Aquarela**, **Marcador**, **Borracha**, **Caneta de seleção** (caneta de seleção), **Borracha de seleção** (borracha de seleção), **Degradê**. Os padrões correspondem a uma nova ferramenta no SAI.

Como no SAI, a grade pode ser modificada: clique com o botão direito em uma célula vazia para adicionar uma nova ferramenta do tipo necessário (incluindo o **Caneta binária** — linhas sem anti-aliasing — e o **Preenchimento**); clique com o botão direito em uma ferramenta para “Duplicar”, “Excluir…”, “Propriedades…” (seu próprio nome e uma segunda linha abaixo) e “Para o grupo”. A lista de novas ferramentas mostra ícones. A grade é mantida entre execuções.

**Grupos de ferramentas** são abas acima das ferramentas comuns, como no SAI 2: “Básicas” e “Binárias” (pincéis binários e de pixel art, borrachas binárias, bucket). Clique com o botão direito em uma aba para “Novo grupo”, “Renomear…”, “Excluir grupo” (suas ferramentas movem-se para o primeiro grupo). Selecionar uma ferramenta por sua tecla abre seu grupo.

| Configuração | Função |
|---|---|
| Dureza | Cinco etapas de borda, da mais macia à mais dura |
| Tamanho | Diâmetro em pixels; `[` e `]` — tamanho anterior ou próximo da grade de tamanhos. A lista à esquerda da barra é o intervalo da barra, como no SAI: ×0,1 (0,1–10), ×1 (1–100), ×5 (5–500), ×10 (10–1000), ×50 (50–5000) |
| Mínimo | Tamanho na pressão mais leve; o ícone de caneta na linha ativa a pressão no tamanho |
| Densidade, Densidade Mínima | Opacidade do traço e seu valor na pressão leve; o ícone de caneta — pressão na densidade |
| “Pressão na mistura” | Pincéis de mistura: a pressão altera a mistura |
| Forma, Textura | A lista e a intensidade são sempre exibidas; o triângulo à esquerda abre o resto |
| Mistura, Diluição, Persistência | Apenas Pincel, Água e Marcador (veja abaixo) |
| Configurações Avançadas: Nitidez, Amplificar Dens., “Pressão na densidade como na versão 1” | Ajuste fino de borda e densidade, como no SAI; os ícones à direita do cabeçalho são “Restaurar configurações reservadas” e “Reservar configurações atuais” |

A grade de tamanhos pode mostrar apenas números e ficar acima das configurações do pincel: “Janela → Lista de tamanhos só com números” e “Lista de tamanhos acima das configurações”. A parte inferior do menu Exibição lista os telas abertas com seu zoom, como no SAI.

**Estabilizador** (barra rápida): 0–100 e S-1…S-7 — quanto maior, mais suave a linha e mais ela atrasa em relação à caneta. (O SAI original limitava os níveis planos a 15; o intervalo foi estendido a 100 após feedback dos usuários — mesmo algoritmo.)

**Linha reta** (botão da barra rápida, como no SAI): cada traço é uma linha reta a partir de onde começa. Shift + clique desenha uma linha a partir do fim do último traço.

**Mistura com a tela** (Pincel, Água, Marcador):

- “Mistura” — quanto da cor da tela se mistura à tinta;
- “Diluição” — quanto da transparência da tela a tinta absorve;
- “Persistência” — por quanto tempo a tinta continua sendo arrastada;
- “Limiar de desf.” — abaixo dessa pressão o pincel apenas espalha.

A água também desfoca a camada abaixo do traço.

**Dinâmica** (a seção “Dinâmica”): links “input → curva → parâmetro” acima da pressão do SAI. Inputs: pressão, velocidade, direção do traço, distância a partir do início do traço, aleatório (velocidade e distância têm uma “Escala” — quantos pixels contam como a amplitude total). Parâmetros: tamanho, densidade (multiplicadores), rotação da ponta e espessura, dispersão ao longo do traço. A curva tem 4 pontos: os extremos sobem e descem, os do meio em qualquer lugar; a curva também pode cair. Exemplos: “Distância → tamanho” com curva decrescente afina o traço; “Aleatório → Dispersão” gera respingos; “Velocidade → Densidade” decrescente torna traços rápidos mais leves. Vários links para um parâmetro se multiplicam (rotação e dispersão somam). “Do plugin” — dinâmicas personalizadas de um plugin instalado (uma função por toque, docs/36-plugins.pt.md). Dinâmicas são salvas no arquivo do pincel.

**Forma e textura** (as seções “Forma” e “textura”, como no SAI 2):

- “Forma” — um círculo simples ou uma mancha da pasta `blotmap`: a borda do traço torna-se irregular seguindo o padrão. “Intensidade” define a intensidade, “Zoom” o tamanho do padrão (10–500 %). A dureza do pincel altera o quanto a mancha é nítida. Após as manchas, a lista inclui os cerdas da pasta `bristle`: cada fio desenha sua própria linha ao longo do traço; “Tamanho do pelo”, “Pelo mín.”, “Aleatório”, “Direção” (Nenhuma, Automático, Direção da caneta).
- “textura” — um padrão da pasta `brushtex` ou o papel da camada atual: em um padrão, as áreas escuras retêm a tinta; no papel da camada, as áreas claras o fazem (como no SAI). “Intensidade”, “Zoom”, “Conforme densidade mín.” (o padrão é mais fraco em pincéis finos e com pressão leve).
- “Ponta” (na seção “Forma”) — um círculo ou uma imagem: cada toque do traço é desenhado com aquela imagem (o lado maior é o tamanho do pincel), “Girar” define seu ângulo. “Adicionar imagem…” na lista, arrastar uma imagem para a janela com Shift, ou abrir um pincel do GIMP `.gbr` transforma uma imagem na ponta da ferramenta atual: escuro sobre branco ou opaco sobre transparente é tinta. Pontas são mantidas na pasta de configurações sob `tips`. O espaçamento padrão do toque é 10 % do tamanho. Com uma ponta, o cursor do pincel é a moldura da imagem com sua rotação.
- “espessura da ponta” comprime a ponta ao longo de seu segundo eixo (um pincel redondo torna-se uma elipse), “Girar” define o ângulo, “ao longo do traço” gira a ponta com a direção do traço: isso cria uma pena de caligrafia (por exemplo, espessura 20 %, rotação 45°).
- Um conjunto de imagens (pincéis do GIMP `.gih`, conjuntos dentro de pincéis do Krita e CSP) — os toques mudam ao longo do traço: em ordem ou “aleatório” (a linha “Conjunto” na seção “Forma”).
- Pincéis do Photoshop `.abr` (“Arquivo → Abrir”, arrastar e soltar ou “Adicionar imagem…”): cada pincel no arquivo torna-se uma ponta separada na lista “Ponta”, o primeiro vai para o pincel atual. Apenas as imagens dos pincéis são usadas; configurações do Photoshop (espaçamento, dispersão e assim por diante) não são transferidas.
- Padrões são fixados ao canvas, não ao traço. Os arquivos de padrão vêm do SAI: se as listas estiverem vazias, insira a pasta do SAI (com `blotmap` e `brushtex`) diretamente na seção; a pasta de papel também funciona.

### Dispersão e caneta de efeitos

A ferramenta de grade “Dispersão” (Scatter do SAI 2 2018+): cada passo do traço coloca uma ou mais formas (a ponta de “Forma → Ponta” ou um círculo). A seção “Dispersão”: “Ângulo por” (none, auto, pen direction), ângulo e seu jitter, escala da forma e jitter de tamanho, “Afastamento” — um deslocamento ao longo do traço até duas vezes o tamanho do pincel (“Todas as direções” adiciona um deslocamento ao longo dele, “Gaussiano” mantém as formas mais próximas da linha), “L:A” e seu jitter, “Quantidade” por passo e seu jitter, “Tamanho absoluto”, “Posição inteira”. Cor: “Principal → fundo”, matiz, saturação e jitter de brilho — para todo o traço ou “Em cada forma”. As distribuições são verificadas contra o SAI 2026 em tempo real.

O “Caneta de efeitos” é um pincel simples cujo traço continua com o modo de mesclagem escolhido na lista “Modo” (multiply, screen, overlay, shade, shine e outros): sobre a pintura pelo modo de fórmula, sobre pixels transparentes como pintura normal. A lista “Modo” funciona também para Scatter.

### Caneta de pixel art e ferramentas binárias

O “Caneta de pixel art” (aba Binary no SAI 2) pinta pontos sem anti-aliasing e sem pressão: o tamanho é arredondado para um inteiro e um ponto é um círculo de pixels exatamente como no SAI (verificado nos tamanhos 1–20). Existem também um borrador binário, um pincel de seleção binário e borrador. “conta-gotas → Cor da camada (ARGB)” (Pixel Art Pen): Alt-click pega a cor e a opacidade do pixel da camada atual; um pixel transparente faz o pincel apagar.

Grupos prontos do SAI 2: clique com o botão direito em uma aba de grupo de ferramentas → “Grupo como no SAI 2” → “Ver.1” (ferramentas estilo SAI 1: Lápis, Pincel, Aquarela, “Tela”, “Paper”, “Crayon”, etc.) ou “Artístico” (pencil, water, oil, gouache, chalk). Formas e texturas vêm da pasta SAI 2 se estiver definida; sem ela as ferramentas pintam sem elas.

### Esfumar

A ferramenta de grade “Esfumar” (do SAI 2 2017-11+): arrasta a pintura da tela junto com o pincel, como um dedo; não deposita sua própria pintura. Strength segue densidade e pressão. “Coloração” (off por padrão) mistura a cor do pincel; abaixo de “Pressão sem cor” o pincel apenas arrasta. Comportamento ajustado ao SAI 2026 em tempo real (nosso próprio modelo, não o código do SAI).

### Desfoque

A ferramenta de grade “Desfoque” (disponível no SAI 2 2020+; clique com o botão direito em uma célula vazia): um pincel que apenas desfoca o que está sob ele e não deposita tinta. “Largura do desfoque” define a distância do desfoque; a densidade segue a pressão (pressão leve — um desfoque suave). Verificado contra a versão oficial do SAI 2 2026.

### Configurações do pincel

- Acima das configurações do pincel — um traço de pré-visualização deste pincel; ele segue as configurações.
- “Avançado → Anti-gancho” corta os curvamentos nas extremidades do traço menores que o comprimento especificado (em pixels de tela) quando o stylus é levantado; enquanto o stylus se move, a extremidade do traço fica atrasada por esse comprimento.
- Shift pressionado durante um traço mantém o traço reto — horizontal ou vertical (conforme o primeiro movimento); solte Shift e o traço fica livre novamente.
- “Opções… → Pressão mínima para o traço” — pressões mais leves não pintam (protege contra toques acidentais), e a pressão do pincel é contada a partir do limiar; o cursor mostra o círculo de menor tamanho.
- Clique com o botão direito em uma célula de ferramenta: “Reservar configurações atuais”, “Restaurar configurações reservadas”, “Desfazer restauração”.

<a id="chapter-7"></a>

## Cor

As cores principais pintam, a cor de fundo fica ao lado (troque-as com a seta ou a tecla X). Uma cor pode ser escolhida na roda, com deslizadores, no misturador, nas amostras ou com o seletor.

- Roda de cor: o anel é matiz, o quadrado é saturação (à direita) e valor (para cima).
- Os botões acima da roda mostram e ocultam as visualizações do painel de cor: a roda, deslizadores RGB (vermelho, verde, azul, 0–255), deslizadores HSV (matiz 0–359, saturação e valor 0–100; “Janela → Modo HSV/HSL”: V-HSV como padrão do SAI, HSL ou HSV). Vários podem ser mostrados ao mesmo tempo; a escolha é lembrada.
- Color Mixer (quarto botão): quatro barras. Clicar numa extremidade de uma barra coloca a cor atual ali; clicar ou arrastar no meio pega a cor misturada — um marcador mostra onde.
- Swatches (quinto botão): clique em uma célula para pegar sua cor; clique com o botão direito — “Registrar cor” (armazenar a atual) ou “Excluir cor”. Duas linhas são visíveis, role para o resto. O misturador e as amostras são mantidos entre execuções.
- A cor com que você pinta é inserida na primeira célula vazia da paleta (as células preenchidas permanecem). Uma paleta GIMP (`.gpl`) ou Krita (`.kpl`) pode ser aberta com “Arquivo → Abrir” ou arrastada para a janela — suas cores preenchem as células da paleta na ordem (substituindo as antigas).
- A seta ao lado dos quadrados de cor principal e de fundo (ou a tecla X) inverte as duas cores.
- Seletor de cor: Alt + clique (ou a ferramenta Seletor de Cor; seu painel possui a opção “Só a camada atual”).

<a id="chapter-8"></a>

## Preenchimento e gradiente

Três formas de preencher: o balde (uma área de uma única cor), preenchimento com laço (uma área delimitada) e gradiente (uma transição suave).

### Preenchimento

- O **balde** preenche uma área conectada de cor similar com a cor principal. A tolerância funciona como na mágica varinha.
- **Fechar lacunas** (balde e varinha): o preenchimento não vaza através de interrupções no traço até duas vezes a sua largura; **Sob a linha** — o preenchimento avança esse número de pixels abaixo da borda do traço, evitando que reste um brilho claro. Em telas muito grandes, o preenchimento com essas opções é mais lento.
- **Reduzir pequenas omissões** (juntamente com “Fechar lacunas”, como no SAI 2026): o preenchimento alcança as pontas mais finas de linhas que se estreitam e as caudas de traços fracos, onde pixels não preenchidos permaneceriam sem isso.
- **Alt+Delete** preenche a seleção (sem seleção — toda a camada).

### Gradiente

A célula “Gradiente” na grade de pincéis (como no SAI). Arraste pelo canvas — a cor muda uniformemente do início ao fim; as pontas podem ser movidas e as configurações alteradas até que você pressione “Aplicar” (Enter); Esc cancela.

- “Forma”: “Linear” ou “círculo” (a partir do início para fora).
- “Cor”: “Principal → fundo” ou “Principal → transparência”.
- “Inverter” troca as pontas, “Curva em S” torna-o mais suave próximo às pontas.
- Com uma seleção, o gradiente aplica-se apenas dentro dela; o travamento de transparência mantém a opacidade.

### Preenchimento com laço

A ferramenta de grade “Preenchimento com laço” (clique direito em uma célula vazia; no SAI 2 desde 2026): delinhe uma área e ela será preenchida com a cor principal. Delinhe livremente, poligonalmente (cliques; duplo clique ou Enter finaliza, Esc cancela) ou ambos (livremente enquanto o botão é mantido pressionado).

“Só áreas fechadas” preenche não o contorno inteiro, mas o que as linhas delimitam no interior (útil para preencher vários pontos em um único movimento): “transparente”, “transparente (fuzzy)”, “cor similar” (a cor onde o contorno começa), “não transparente” e suas tolerâncias. **“Tolerância de falhas”** fecha lacunas nas linhas — um anel com uma lacuna é preenchido quando a tolerância excede metade da lacuna. “Dilatar” expande o preenchimento por aquele número de pixels; “Ignorar partes pintadas” preenche apenas pixels vazios; “Pesquisar em” — a camada atual, camadas marcadas “Fonte de seleção” ou a imagem mesclada. O preenchimento permanece dentro da seleção, a menos que “Ignorar seleção” esteja ativado.

<a id="chapter-9"></a>

## Camadas de texto

Camadas de texto de arquivos `.sai2` são exibidas com a fonte escolhida no SAI (se instalada) e salvas como estavam. A ferramenta Texto (“botão T”) funciona como no SAI: um clique no canvas cria uma camada de texto de uma vez e você digita diretamente no canvas (Enter para uma nova linha, setas, Home/End, Backspace/Delete; Esc ou outra ferramenta finaliza; clique no texto selecionado para editá-lo). As configurações estão no painel da ferramenta: Vertical, cor (a cor principal), tamanho, Negrito, Itálico e uma lista de fontes com busca; elas alteram o texto imediatamente. Toda a edição é um único passo de desfazer. Pincéis não pintam sobre texto — rasterize-o primeiro (“Camada → Rasterizar camada”). Réguas de perspectiva de versões mais recentes do SAI não são exibidas, mas também são salvas.

<a id="chapter-10"></a>

## Camadas

Uma camada é uma folha transparente para pintar. Uma imagem geralmente é construída a partir de várias camadas: linhas, cor, sombras, fundo. Dessa forma, qualquer parte pode ser ocultada, movida, recolorida ou corrigida sem tocar no resto. As camadas são empilhadas na lista à esquerda; as superiores ficam sobre as inferiores, e as camadas podem ser agrupadas em pastas.

- Botões e o menu “Camada”: nova camada, nova pasta, nova camada de linhas, nova camada de formas, copiar, excluir, apagar (Delete), transferir para baixo (F), mesclar para baixo (Ctrl+E), ordem, espelhar, rotacionar camada em 90° (em torno do centro da pintura), “contorno”, “Luminância em opacidade”, “Rasterizar camada”, “Mesclar camadas visíveis” (camadas visíveis em uma nova camada, as ocultas permanecem), “Achatar imagem”, “Propriedades da camada” (nome; também um duplo clique na camada).
- **“contorno”** — como no SAI: desenha o contorno da pintura da camada com a cor principal, 1–25 px para dentro, centralizado ou para fora; “Aplicar também às bordas da tela” também desenha onde a pintura encontra a borda do canvas.
- **Ordem**: arraste uma camada na lista com o mouse ou a caneta. A camada arrastada fica opaca no lugar e uma etiqueta segue o cursor. Uma barra azul com marcas de extremidade mostra onde ela irá (o topo de uma linha — acima daquela camada, o fundo — abaixo dela, acima ou abaixo da lista inteira — para o topo ou o fundo da lista); passar o cursor sobre o meio de uma pasta desenha seu contorno — a camada vai para dentro e a pasta se abre. Um cursor “não permitido” significa que não pode ser solto ali (mesmo lugar, ou uma pasta dentro de si mesma). A lista rola nas bordas, Esc cancela o arraste, Ctrl+Z desfaz um movimento concluído.
- **Propriedades**: modo de mesclagem (os 28 modos do SAI), opacidade, visibilidade (o olho na lista), “Máscara de recorte” (visível apenas dentro da camada abaixo), “Passagem” da pasta.
- **Travamentos**: “Preservar opacidade” (o pincel muda apenas a cor), proteger contra pintura, proteger contra movimentação, proteger contra modificação.
- **“Fonte de seleção”**: a varinha mágica e o balde leem a cor de todas as camadas marcadas juntas. Prático para preencher cor sob traços mantidos em uma camada separada.
- **Ctrl + clique em uma miniatura** — selecionar pela opacidade da camada. Com Shift — adicionar, com Alt — subtrair.

### Papel (textura da camada)

Nas propriedades da camada, a seção “textura”: escolher uma textura, escala (10–500 %) e intensidade (0–100). A pintura da camada fica irregular, como em papel; funciona também para pastas.

As texturas são retiradas da pasta `papertex` do SAI (o GrazySAI não as inclui). Se a lista estiver vazia, digite o caminho para essa pasta no campo acima da lista e pressione OK; o caminho é lembrado. Arquivos `.sai2` com papel abrem e salvam com ele.

### Colorir a partir do contorno

Em uma nova camada, coloque manchas de cor nas áreas a preencher (uma mancha — uma área, cores diferentes — áreas diferentes) e escolha “Camada → Colorir pelo traço”. As cores se espalham até as linhas de todas as camadas visíveis; pequenas lacunas no contorno (até ~6 px) não deixam a cor passar quando ambos os lados têm suas próprias manchas. O resultado é uma nova camada “colorir” em modo Multiplicar abaixo da camada de manchas, como pixels normais que você pode retocar com um pincel. A camada de manchas permanece — oculte-a se preferir.

### Máscaras de camada

- **Criar**: o botão “Nova máscara de camada” abaixo da lista de camadas ou “Camada → Nova máscara de camada”. Um miniatura da máscara aparece à direita da miniatura da camada, e o pincel pinta na máscara imediatamente.
- **Pintar na máscara**: clique na miniatura da máscara (ela fica contornada). Preto oculta a camada, branco a mostra, cinza a mostra parcialmente; o borracha mostra. Clique na miniatura da camada para pintar na camada novamente.
- “Camada → Aplicar máscara” apaga a parte oculta da camada e remove a máscara; “Excluir máscara” remove a máscara sem alterar a camada.
- A máscara se move, transforma e inverte junto com sua camada. Merge Down funciona com camadas mascaradas também: a máscara da camada inferior é aplicada a ela.
- Máscaras de arquivos SAI abrem e salvam.

### Efeitos de camada

Propriedades da camada, seção “Efeitos de camada”:
- **Orla** — a pintura engrossa ao longo da borda, como aquarela; largura 1–15, intensidade 0–100;
- **Bicolor** — cada canal de cor é ou cheio ou vazio; limite 0–100.

Apenas camadas normais (não pastas).

### Estilos de camada

“Camada → Estilo e correção da camada…” (similar ao “Propriedades da camada” do Clip Studio e “Estilos de Camada” do Photoshop): um **contorno externo** (largura 1–64, cor, opacidade), uma **sombra projetada** (deslocamento, desfoque), um **brilho externo** e uma **sobreposição de cor**. Os pixels da camada não são alterados — o estilo é computado para exibição e ao achatar; uma camada estilizada mostra “fx” na lista. Funciona apenas em camadas normais (não em pastas, linhas ou camadas 3D). O SAI e o PSD não reconhecem esses estilos: antes de entregar o arquivo, pressione “Aplicar estilo aos pixels” — o estilo torna-se a imagem da camada (reversível).

### Camadas de correção

“Camada → Nova camada de correção”: **mapa de gradiente** (brilho → cor por pontos de parada; pré-definições, “Inverter”), **níveis**, **matiz/saturação**, **brilho/contraste**, **inverter**, **posterizar**, **limiar**. Tal camada não possui pixels: recolora tudo abaixo dela em sua pasta (no nível superior também o papel branco do canvas, como no Clip Studio); com recorte — apenas a camada abaixo. Opacidade, modo de mesclagem e máscara funcionam como numa camada normal; é possível pintar apenas em sua máscara. As configurações estão na mesma janela “Estilo e correção da camada…”. “Mesclar com a inferior” aplica a correção aos pixels da camada abaixo. Em `.sai2` as camadas de correção e estilos são mantidos nos blocos próprios do GrazySAI: o SAI mostra uma camada vazia e a imagem sem o estilo, enquanto a imagem achatada do arquivo os inclui.

### Camadas de traços e formas

- **Camada de linha**:
  - o pincel desenha curvas, não pixels;
  - ao levantar o pincel, o traço torna-se um caminho com pontos de controle e pressão, como no SAI.
- **Ferramentas de linha** (no painel quando uma camada de linha está selecionada):
  - Pincel (N);
  - Linha e Curva — cliques posicionam pontos e o caminho passa reto ou suavemente por eles: duplo clique ou Enter finaliza, Esc cancela, Ctrl+Z remove o último ponto;
  - Borracha (E) — deleta um caminho inteiro;
  - Peso — define o tamanho do pincel;
  - Cor — recolora com a cor principal;
  - Edit (I) — arraste um ponto de controle; um clique em um ponto seleciona-o (ou deseleciona-o). Arrastar um ponto selecionado move todos os selecionados. Curvas e pontos são desenhados sobre o canvas como no SAI: pontos são bolinhas verdes, extremidades são losangos amarelos, pontos selecionados são círculos grandes. “Selection → Selecionar pontos de controle na seleção / Selecionar traços com a seleção” pega os pontos (ou caminhos inteiros) sob o contorno da seleção e solta o contorno; “Desmarcar todos os pontos de controle” os limpa;
  - Pressure (P) — arraste um ponto de controle para cima ou para baixo.
- **Camada de formas**: “Curva” cria uma forma a partir dos pontos clicados, como a linha de traço e curva; “Cor” recolora a forma clicada com a cor principal; “Editar” arrasta os nós. Ou escolha um retângulo, elipse ou triângulo no painel e arraste sobre o canvas.
- **Ferramentas de rasterização**: pincéis, preenchimento e filtros não editam essas camadas. “Camada → Rasterizar camada” torna a camada normal.
- **Como salvar**: curvas são salvas em `.sai2` como curvas.

<a id="chapter-11"></a>

## Seleção e movimentação

Uma seleção limita onde pincéis, preenchimentos e filtros atuam. O que está selecionado pode ser copiado, movido e transformado.

### Seleção

| Ferramenta | Como usar |
|---|---|
| Retângulo (M) | Arraste; um clique sem arrastar deseleciona |
| Laço (L) | Desenhe ao redor. Com “poligonal” nas configurações da ferramenta, cliques posicionam cantos, Enter ou um duplo-clique fecha, Esc cancela; “Suavização de borda” dá uma borda suave ou em degraus |
| Varinha Mágica (W) | Clique; a tolerância está no painel |
| SelPen e SelErs | Pinte a seleção com um pincel |

- Shift — adicione à seleção, Alt — subtraia, Shift+Alt — mantenha a interseção.
- Ctrl+A — selecione tudo, Ctrl+D — deselecione, Ctrl+H — oculte ou mostre o contorno.
- O menu “Seleção” tem inverter; “Expandir seleção” e “Contrair seleção” por 1–25 px com pré-visualização (cantos são cortados a 45°, como no SAI); dilate e erode por 1 px.
- Pincéis, preenchimento, filtros e Delete atuam apenas dentro da seleção.

### Área de transferência

- **Ctrl+C** copia o desenho da camada dentro da seleção (sem ela — tudo), **Ctrl+X** corta, **Ctrl+V** cola como uma nova camada acima da atual (nossa cópia cai no mesmo lugar, uma imagem de outro programa no meio do canvas); Move fica ativado após colar. Como no SAI.
- “Editar → Copiar pelos limites da seleção” copia todo o retângulo da seleção, sem a borda suave.
- “Arquivo → Tela da área de transferência” (Ctrl+B) cria um novo canvas do tamanho da imagem do clipboard.

### Mover e transformar

- **Mover**: a ferramenta Move, Ctrl + arrastar com qualquer ferramenta, ou as setas do teclado, como no SAI: Ctrl+setas corta a parte selecionada e a move com o contorno, Alt+setas move apenas o contorno da seleção; sem seleção ambos movem a camada (por 1 px; com Shift — por 10).
- **Transformar (Ctrl+T)**:
  - cantos e pontos médios dos lados — tamanho;
  - Ctrl + canto — deformação livre (cada canto separadamente);
  - o painel tem os modos do SAI: “livre”, “Redimensionar”, “Deformar” (cantos sem Ctrl), “Girar”; “Perspectiva” 0–100 — 0 estica uniformemente (bilinear), 100 adiciona perspectiva;
  - arrastar dentro da moldura — mover, fora — rotacionar;
  - o método de resampling está no painel;
  - **Grade e malha** (deformação de grade do SAI 2 2026): uma grade de nós repousa sobre a imagem — Division 2×2…5×5 ou a sua própria até 32×32. Com Lattice os nós puxam a imagem suavemente (a imagem não chega ao nó), com Mesh a imagem passa pelos nós. Arraste os nós; dentro — move a grade inteira. Sobreposição: onde a imagem dobra sobre si — Overwrite ou Blend. Se a moldura já foi movida, ela é aplicada primeiro e a grade repousa sobre o resultado;
  - Enter — aplicar, Esc — cancelar.

<a id="chapter-12"></a>

## Tela e visualização

O **tela** é a área de trabalho de uma imagem. A **visualização** é como você a vê: zoom, rotação, espelhamento. A view pode ser alterada de qualquer jeito sem mudar a imagem.

### Zoom, deslocamento e rotação

- **Exibir**:
  - roda do mouse — zoom no cursor; Space ou botão central + arrastar — pan;
  - Ferramenta Zoom: clique para ampliar, Alt + clique para reduzir; ative o arrastar para a esquerda e para a direita nas Opções para um zoom suave em torno do ponto onde o arrasto começou;
  - Shift+PageUp / Shift+PageDown — rotaciona em 15°, Shift+Home — restaura o ângulo;
  - H — inverte a visualização.

A rotação e o espelhamento da visualização alteram apenas a exibição, não a imagem.
- **Girar vista** é uma ferramenta: arraste no canvas, clique duplo para restaurar; o ângulo e os botões de rotação também estão no navegador.
- “Exibir → Grade de pixels (a partir de 800%)” — linhas finas entre os pixels do canvas em 800% de zoom e acima.
- “Exibir → Modo contínuo (a tela se repete)” — o canvas é exibido em mosaico 3×3, e um traço que sai de uma borda continua pela borda oposta: útil para texturas sem emenda. Preenchimento, seleção e filtros funcionam como de costume.

### Segunda visualização do desenho

- “Exibir → Nova vista” adiciona outra aba do mesmo canvas com seu próprio zoom, posição, rotação e espelhamento (a aba mostra o número da visualização). Fechar uma visualização mantém o canvas enquanto outra visualização dele estiver aberta. Uma tecla pode ser atribuída em Atalhos.
- “Exibir → Nova vista flutuante” abre uma segunda janela sobre o mesmo canvas com seu próprio zoom, posição, rotação e espelhamento; você pode pintar nela.
- “Janela → Imagem de referência…” (ou arraste uma imagem para a janela com Ctrl) — uma imagem de referência em sua própria janela pequena sobre o canvas. O controle deslizante “opacidade” torna a janela transparente para que o canvas apareça por baixo; “Zoom” ou a roda sobre a imagem redimensiona-a; o pincel de cor ou Alt + clique seleciona uma cor; arraste a janela para movê-la. Várias podem estar abertas.
- O final do menu Visualização lista os canvases abertos para alternar. “Arquivo → Recentes → Limpar a lista”.

### Tamanho e fundo da tela

O canvas maior no programa é de 30000×30000 pontos. Arquivos `.sai2` maiores (até 100000×100000, como no SAI 2) podem ser convertidos pelo GrazySAI Convert. Quando zoomed out, canvases grandes são exibidos como cópias reduzidas, o que consome pouca memória.

- O menu “Tela”:
  - alterar resolução (a imagem é resampled);
  - alterar tamanho do canvas (a imagem não é escalada, âncora 3×3);
  - espelhar;
  - girar 90°;
  - “Converter para tons de cinza…” — todas as camadas tornam-se cinza (com aviso; apenas Desfazer restaura a cor).
- “Arquivo → Novos” possui tamanhos pré-definidos: selecione um da lista, “+” adiciona o tamanho atual, “Editar” atribui ao pré-definido o tamanho atual, ↑ ↓ reordenar, “Excluir…”; o nome do pré-definido é editado abaixo.
- “Tela → Recortar tela pela seleção” ajusta o canvas ao retângulo da seleção.
- “Tela → Fundo”, como no SAI: transparente (mostrado como xadrez claro ou escuro, branco, preto ou sua cor) ou opaco branco, preto ou sua cor; “Cor de fundo da tela”. O fundo é salvo em `.sai2` da mesma forma que o SAI.
- “Tela → Cor dos efeitos de camada” define como efeitos de borda e texturas de papel tinteiam uma camada: Normal, Vivid, Deep, Multiply, Ver.1 Like. Aplica-se ao canvas inteiro e é salvo em `.sai2`.

<a id="chapter-13"></a>

## Réguas e simetria

Uma régua guia um traço. A simetria o repete como imagem espelhada.

### Régua

“Régua → Mostrar régua” (Ctrl+R). Enquanto a régua está visível, todo traço repousa inteiramente sobre ela, independentemente do ponto de início.

- **Linear**: uma faixa translúcida; a linha é sua borda. Ctrl + arrastar a faixa para movê-la; com “Travar pivô” — para girá-la em torno do pivô (o cruzamento).
- **Elipse**: um anel; os traços repousam sobre sua borda externa. Segurando Ctrl mostra-se uma moldura: dentro — mover, fora — girar, um lado ou um canto — esticar.
- **Perspectiva: 1, 2 ou 3 pontos**: o horizonte, raios a partir dos pontos de fuga (verde, azul, vermelho) e guias através do cursor. Um traço corre reto a partir de onde começa em direção ao ponto de fuga para o qual seu primeiro movimento aponta (um ponto também fornece horizontais e verticais, dois pontos fornecem verticais). Ctrl + arrastar um ponto de fuga para movê-lo. Nossa própria versão: não é salva no arquivo.
- **Linhas paralelas**: a mesma faixa que Retilínea, mas o traço corre reto, paralelo a ela, a partir de onde começa.
- **Elipses concêntricas**: o mesmo anel que Elíptica, mas o traço segue a elipse com o mesmo centro, forma e inclinação através do ponto de início.
- **Vanishing Point (raios)**: o traço vai em linha reta do início até o ponto; Ctrl + arrastar move o ponto. Um guia que passa pelo cursor mostra para onde o traço irá.
- “Ignorar régua” (menu ou botão da barra rápida) — desenhe livremente sem ocultá-lo; “Redefinir régua” — coloque-o novamente no centro da visualização.

### Simetria

“Régua → Simetria” repete cada traço espelhado: “Esquerda ↔ direita”, “Cima ↔ baixo” ou “Ambos os eixos” (o eixo é o meio do canvas, mostrado tracejado). Funciona para todos os pincéis, o pincel de seleção e as máscaras. **Radial** — 1–20 partes ao redor de um centro: “Espelhado” dá tantos eixos quantas forem as partes (2N cópias), sem ele N cópias rotacionadas; “Ângulo” gira o primeiro eixo, “Centro” é um ponto do canvas. Essas configurações são mantidas pelo programa, não no `.sai2`.

<a id="chapter-14"></a>

## Filtros

O menu “Filtro”; com uma seleção o filtro atua apenas na parte selecionada. Uma janela de filtro abre com as configurações da última vez (mesmo após Cancelar); “Redefinir” restaura os padrões. A prévia é calculada em segundo plano, então a janela não congela.

- **Matiz e saturação** (Ctrl+U), com um modo “colorir”.
- **Brilho e contraste** (e cor “Profundidade”).
- **níveis** (pontos preto e branco de entrada e saída, gama) e **Curvas** (tom através de uma curva com dois pontos, como a curva de pressão).
- **Desfoque gaussiano** (raio 0,1–40) no submenu Desfoque; ao lado, como no Clip Studio Paint: Média, Desfoque e Desfoque Mais, Desfoque de Lente (bokeh), Movimento, Radial e Spin Blur, Suavização.
- **Nitidez**, **Mais nitidez**, **Máscara de nitidez** (raio, quantidade, limiar) no submenu Nitidez.
- **Remover poeira** (pequenas manchas ou buracos até um tamanho) e **Ajustar espessura da linha** (afinar ou engrossar de 1–20 px) no submenu Correção.
- **Mediana** (Correção, raio 1–5): remove manchas isoladas sem desfocar as bordas.
- Efeito: aberração cromática, ruído, mosaico, cristalizar, filme retro; Render: Ruído de Perlin (o padrão substitui o conteúdo da camada).
- Desenho de Lápis (espessura, escuridão, hachuras, manter cor) e Artístico (traço, níveis de luminosidade, contornos) no submenu Efeito.
- Distorcer: Pinch, Ripple, Fish-eye Lens, Polar Coordinates, Wave, Twirl; o centro e o raio são definidos com controles deslizantes.

As alterações aparecem no canvas imediatamente. OK aplica, “Cancelar” desfaz.

<a id="chapter-15"></a>

## Animação e marionete

Animação é uma pasta de animação com camadas como quadros (cels) e uma linha do tempo que decide qual quadro é exibido. Marionete deforma uma imagem com pinos; chaves na linha do tempo transformam isso em movimento.

### Animação e linha do tempo

Como no Clip Studio Paint. “Animação → Nova pasta de animação” cria uma faixa de pasta com o primeiro cel “1” e abre a janela “Linha do tempo”. As camadas dentro da pasta são cels; “Novo cel” adiciona o próximo e o coloca no quadro atual. Um cel permanece até a próxima chave; clique com botão direito em uma célula da linha do tempo para escolher qual cel exibe a partir desse quadro, “Quadro vazio”, “Remover chave”, “Copiar cel” e “Colar cel” (uma cópia da camada como um novo cel nesse quadro); tudo reversível. Uma chave pode ser arrastada para outro quadro; com **Alt**, ela é copiada. Clicar na régua ou em uma célula vai para esse quadro (seu cel é selecionado). Você pode pintar apenas no cel exibido no quadro atual. Uma camada movida fora da pasta ou excluída deixa quadros em branco em suas chaves.

A janela tem ir ao início, anterior, play/stop, próximo, ir ao fim, “Loop”, **Onion skin** (cels vizinhos semi-transparentes e com tom: anteriores vermelhos, posteriores azuis; contagem, opacidade e cores em “Animação → Configurações de Onion skin…”), “Linha do tempo” (desligado — todos os cels da pasta são visíveis), taxa de quadros, contagem de quadros e o intervalo de reprodução.

“Animação → Exportar animação”: **GIF**, **APNG** (PNG animado em cores completas), **Quadros PNG…** (um arquivo por quadro) e **Vídeo MP4** — apenas quando ffmpeg está instalado (caso contrário, o item fica cinza). O intervalo de reprodução é exportado, sem onion skin. Em `.sai2`, as chaves e configurações da linha do tempo vivem no bloco próprio do GrazySAI na pasta de animação; SAI exibe a pasta com todos os seus cels.

### Marionete (Puppet)

Como a Marionete no After Effects. “Camada → Marionete (Puppet)…” → “Tornar marionete”: uma malha triangular é construída ao longo do contorno da imagem da camada (**Expansão** — margem ao redor do contorno, **Densidade** — quanto mais fina), os pinos puxam a malha e a imagem se deforma “da forma mais rígida possível” (as partes não se esticam desnecessariamente). Um clique na imagem coloca um pino do tipo escolhido:
- **Posição** — um ponto que você arrasta;
- **Rigidez** — não se move, endurece a área (**Quantidade**, **Alcance** — raio);
- **Curvatura** — rotação e escala da área ao redor dele (arraste para rotacionar), sua posição segue por si só;
- **Avançado** — ponto, rotação e escala;
- **Sobreposição** — o que fica na frente quando as partes se sobrepõem (**Na Frente**, **Alcance**).

Um pino move toda a malha, o segundo a rotaciona (e estica) em torno do primeiro, a partir do terceiro a malha se curva. Arrastar um pino define uma chave no quadro atual da linha do tempo; entre as chaves o movimento é suave. Uma marionete possui sua própria faixa de linha do tempo: losangos marcam os quadros com chaves; clique com o botão direito para “Definir chave”, “Remover chave”, “Copiar chave”, “Colar chave”; um losango pode ser arrastado, com Alt ele é copiado. **Ctrl + arrastar** grava o quadro a quadro em tempo real (os quadros avançam na taxa da linha do tempo). Você não pode pintar sobre uma marionete — “Remover marionete” restaura a imagem original. A exportação de animação recalcula a marionete para cada quadro. Em `.sai2` a imagem fonte e os pinos são mantidos no bloco próprio do GrazySAI; o SAI vê a imagem do quadro atual.

<a id="chapter-16"></a>

## Camada 3D

“Camada → Nova camada 3D…” (ou “Arquivo → Abrir”, ou arraste o arquivo para a janela) converte um modelo glTF (`.glb`, `.gltf`), VRM (VRoid), OBJ, FBX, PMX (MikuMikuDance) ou COLLADA (`.dae`, SketchUp) em uma camada: uma figura para proporções, um objeto, um ambiente ou uma rua. Nenhum modelo é incluído — traga o seu. O FBX provém de Cinema 4D, Maya, 3ds Max, Blender, Daz, Mixamo: o esqueleto, os morfing (blend shapes), os materiais e as texturas são lidos — embutidos ou localizados ao lado do arquivo (também na pasta `<name>.fbm`); eixos e unidades são convertidos automaticamente. O PMX traz ossos, morfing de vértices e texturas das pastas ao lado, conforme os caminhos no arquivo (física e morfing de ossos não são lidos; re-salve um antigo `.pmd` no PMX Editor). O COLLADA traz nós, malhas, cores de materiais e texturas; malhas com skinning chegam em sua pose de vínculo, sem ossos. Do Cinema 4D use “Arquivo → Exportar → FBX” (ou glTF). Malhas glTF comprimidas (Draco, meshopt) não são lidas — salve o modelo sem compressão.

A janela “3D” abre sozinha quando uma camada 3D é selecionada (novamente — “Camada → Janela 3D”):

- “Mouse no canvas”: **câmera** — arraste para orbitar, com Shift para mover, com Ctrl para zoom; **pose** — as articulações aparecem como pontos; segure uma e arraste: o osso seguinte gira em direção ao ponteiro (o cotovelo dobra o antebraço, o ombro o braço inteiro); **pintura** — o mouse funciona como usual.
- “câmera”: orbitar, inclinar, distância, campo de visão (menor — perspectiva “teleobjetiva” achatada, maior — “grand angular”), horizonte, “Enquadrar”.
- “Exibição”: cor e luz (as cores e texturas do modelo), figura de argila (bom para copiar formas), silhueta, contorno; direção da luz, cor e largura da linha.
- “Objetos”: uma cena pode conter vários modelos (“Adicionar…”), cada um com sua própria posição, rotação e tamanho.
- “Articulações e partes”: a árvore do modelo; o checkbox oculta uma parte; a articulação selecionada tem ângulos exatos X, Y, Z, “Redefinir”, “Redefinir toda a pose”; partes da cena sem esqueleto podem ser movidas.
- “Morfos (forma)”: formas embutidas no modelo (peso, expressões faciais etc.).
- **Poses**: “Espelhar pose” inverte os lados esquerdo e direito (articulações com “Left/Right”, “.L/.R” ou “_L/_R” no nome); “Salvar pose…” salva a pose sob um nome (na pasta `poses` do diretório de configurações; funciona com outro modelo que possua os mesmos nomes de articulações); “Usar pose” lista as salvas (✕ exclui).
- **arrastar a ponta**: no modo “pose”, alterne entre “rotate joint / arrastar a ponta”. No segundo modo, segure uma mão, pé ou outra articulação: ela segue o ponteiro, e as duas articulações acima dela (antebraço e braço, perna e coxa) giram automaticamente.
- **Câmera a partir da régua de perspectiva**: ative “Régua → Perspectiva: 2 pontos” (ou 1 point), posicione os pontos de fuga no seu desenho e pressione “Pela régua de perspectiva” — inclinação do horizonte, inclinação da câmera, rotação e campo de visão seguem (dois pontos correspondem aos eixos X e Z do modelo; um ponto corresponde ao eixo Z).
- **Em linhas**: na janela “3D”, seção “Exibir” → “Em linhas” cria uma nova camada de linhas acima da camada 3D: o contorno do modelo, arestas e dobras (faces em ângulo acima de “Dobra a partir de”) como curvas; linhas ocultas são removidas. Cor e espessura como no contorno. As curvas podem ser editadas com ferramentas de linhas.

Cada edição é um passo de desfazer (Ctrl+Z). Pinte em uma camada comum acima; “Camada → Rasterizar camada” converte a camada 3D em uma imagem comum. O modelo é armazenado dentro do `.sai2`; o SAI 2 abre esse arquivo e exibe a última imagem da camada. Uma camada 3D pode ser excluída do registro de processo como qualquer outra camada.

<a id="chapter-17"></a>

## Biblioteca de pincéis

Pincéis de outros programas são reunidos na **biblioteca** — a pasta própria do programa (`library/` no diretório de configurações; os arquivos originais também são copiados ali, para dentro de `originals/`).

- **Adicionar…**: arraste arquivos de pincéis para a janela do programa — `.saitdat`, `.saitgrp` e `.ini` + `.bmp` (formas dispersas do SAI 2), `.sut`, `.bfps` (Clip Studio Paint), `.kpp`, `.bundle` (Krita), `.abr` (Photoshop), `.gbr`, `.gih` (GIMP), `.gsbrush`, `.gsbrushes` (GrazySAI) — **vários de uma vez ou uma pasta inteira** (subpastas também são pesquisadas). O mesmo vale para “Arquivo → Abrir” ou o botão “Adicionar…” na janela da biblioteca (vários arquivos podem ser selecionados). Um pincel de um conjunto já existente não é adicionado duas vezes. Com Shift, um pincel de imagem do GIMP ou Photoshop ainda se torna a ponta do pincel atual.
- **A janela** “Janela → Biblioteca de pincéis…” (disponível quando a biblioteca possui pincéis; abre automaticamente em “Novos” após adicionar). Como o docker de presets do Krita, a paleta de materiais do Clip Studio e o painel de pincéis do Photoshop: seções à esquerda — “Todos”, “Favoritos”, “Novos”, “Origem” (Clip Studio, Krita, Photoshop, GIMP, GrazySAI), “Conjuntos” (por arquivo original), “Etiquetas”; no topo, busca por nome, conjunto e tag, tamanho do cartão, visualização “Cartões” ou “Lista”; um cartão mostra uma amostra de traço, o nome, a origem e o conjunto (um ponto — novo, uma estrela — favorito).
- **Janela separada** (padrão) — sua própria janela do sistema: mova-a para outro monitor e ative “Sempre por cima”; desmarcado — uma janela flutuante dentro do programa.
- Clique em um cartão para selecioná-lo (abaixo — nome e tags separadas por vírgula); **duplo clique** ou “Pôr na grade” insere o pincel na grade, na aba “Biblioteca”, e o seleciona (novamente — apenas selecionado). Clique direito — “Aos favoritos”, “Remover da biblioteca”.
- Para remover um **conjunto inteiro**, clique em “×” ao lado de seu nome em “Conjuntos” e confirme. Seus pincéis são removidos da biblioteca; cópias de backup dos arquivos importados em `originals/` permanecem.

As ferramentas personalizadas do SAI 2 (2020+) residem em “Documents\SYSTEMAX Software Development\SAIv2\settings\ custool”: `nrm` para camadas normais, `ink` para traços e `shp` para formas. Um arquivo `.saitdat` é uma ferramenta, `_N.saitgrp` um grupo (aba); você pode arrastar a pasta inteira `custool` ou uma pasta de aba. Migrados: o tipo (lápis, pincel, água, marcador, dispersão, etc.), tamanho, tamanho mínimo, densidade, passo de dureza, pressão, amplificação de pressão e densidade “Ver.1”, mistura, diluição, persistência, limiar de desfoque, forma (mancha, cerdas) e textura — por nome da pasta do SAI 2 (`brushfom`, `brushtex`). O pincel de traço, linha e curva tornam-se um pincel com as mesmas configurações e alternam para sua ferramenta em uma camada de traço; borracha, peso, cor, editar, pressão e curva de forma são botões do painel aqui. Ferramentas binárias de traço não são convertidas. Dispersões de formas do SAI 2 (`settings\scatter\name.ini` e `name.bmp`) tornam-se pincéis de Dispersão com aquela forma e configurações.

Pincéis `.abr` do Photoshop (versão 6 e posterior) vêm com suas configurações: tamanho, espaçamento, dureza de pincel redondo, ângulo da ponta e arredondamento, pressão no tamanho e opacidade, dispersão, contagem, ruído de tamanho/ângulo/arredondamento, dinâmica de cor (pincéis com dispersão ou ruído tornam-se pincéis de Dispersão). Textura, pincel duplo, ruído e bordas molhadas são ignorados.

Pontas `.svg` (Krita e qualquer imagem SVG) são lidas como pontas: preto é tinta.

Pincéis Krita: um preset `.kpp` ou um pacote `.bundle` abrem da mesma forma — “Arquivo → Abrir” ou arrastar e soltar; os pincéis vão para o final da grade (todos de um pacote). Migrados: tamanho, opacidade e fluxo, dureza de pincel redondo (“Fade”), espaçamento, pressão no tamanho e opacidade (o valor mínimo da curva), borracha, esfumar e uma ponta de imagem (`.png`, `.gbr`, `.gih`) com sua rotação. A ponta é procurada no pacote, ao lado do preset, em uma pasta `brushes` e nos pacotes Krita neste computador. Pincel mascarado, textura, dispersão e outros sensores Krita são ignorados; a barra de status lista o que foi ignorado.

Pincéis do Clip Studio Paint: um pincel exportado `.sut` (no CSP: Sub tool palette → menu → “Export sub tool”) ou a paleta `BrushPreset.bfps` aberta com “Arquivo → Abrir” ou por arrastar e soltar. Transferidos: tamanho (milímetros a 350 dpi), opacidade e fluxo (para densidade), dureza (ao passo mais próximo), espaçamento fixo, pressão no tamanho e opacidade, mistura de cor e textura de papel de um `.sut` (armazenada na pasta de configurações sob `brushtex`). A ponta de imagem é extraída da miniatura de material do CSP (uma aproximação). O que o GrazySAI não possui — spray, pincel duplo, espessura da ponta, borda aquarela — é ignorado, e a barra de status o lista. O traço parece o do CSP, mas não é idêntico: os motores diferem. Uma paleta `.bfps` não tem imagens (refere-se a materiais do CSP), então apenas as configurações são transferidas.

### Arquivos de pincéis personalizados

Pincéis próprios: clique com o botão direito em uma célula da grade → “Salvar pincel…” (um arquivo `.gsbrush`) ou “Arquivo → Salvar conjunto de pincéis…” (todas as ferramentas da grade — `.gsbrushes`). O arquivo contém todas as configurações, a ponta de imagem, a textura e um traço de amostra; abra-o com “Arquivo → Abrir” ou por arrastar e soltar — os pincéis vão para o final da grade. Manchas e cerdas da pasta do SAI viajam apenas pelo nome. Layout do arquivo: `docs/35-gsbrush-format.md`.

<a id="chapter-18"></a>

## Oficina de pincéis (GrazySAI Studio)

A oficina é um programa separado onde um pincel ou um plugin é criado e testado sem tocar em uma imagem.

Passo a passo: criar e compartilhar um pincel — [docs/37-brushes-guide.pt.md](37-brushes-guide.pt.md).

Um programa separado ao lado do GrazySAI: `GrazySAI-Studio` (`GrazySAI-Studio.exe` no Windows). Lá você cria um pincel e o testa imediatamente, sem tocar no programa de pintura.

- À esquerda — configurações: nome, tipo (lápis, pincel, aquarela…), tamanho e densidade com pressão, dureza, espaçamento, mistura, ponta (uma imagem, pincéis do GIMP ou “Criar”: círculo, quadrado, spray, giz), rotação e espessura, textura, dinâmica “input → curve → parameter”.
- No centro — a faixa de teste: o traço de amostra é redesenhado a cada mudança, e no resto da faixa você pode desenhar com o mouse (pressão do “Pressão do mouse” slider) ou com uma caneta. “Limpar” apaga tudo.
- “Salvar” / “Salvar como” — um arquivo de pincel `.gsbrush` que você pode compartilhar.
- **“Exportar para o GrazySAI”** — o pincel aparece imediatamente no GrazySAI em execução (no final da grade, rotulado “Studio”); exportar novamente substitui o existente em vez de adicionar um novo. Não é necessário fechar nenhum dos programas. O pincel é mantido na pasta de configurações sob `brushes/dev/`.
- Você pode arrastar uma imagem ou um arquivo de pincel para a janela da oficina.

A aba **“Plugin”** é para plugins: `plugin.txt` e `main.lua` no editor à esquerda, “Teste” à direita — escolha um comando, configure seus campos e pressione “▶ Testar na imagem de exemplo” para ver “antes” e “depois”, o log e um erro com seu número de linha. “Novo a partir de exemplo” (inverter, grade, ruído), “Salvar” (`.gsplugin`) e **“Exportar para o GrazySAI”** — o plugin aparece imediatamente no menu “Plugins” do GrazySAI em execução (pasta `plugins/dev/`).

<a id="chapter-19"></a>

## Plugins

Um plugin adiciona comandos ao menu “Plugins” (um arquivo `.gsplugin`). Para instalar: “Arquivo → Abrir” ou arrastar o arquivo para a janela → uma janela com a descrição → “Instalar”. Um comando com parâmetros abre uma pequena janela (deslizadores, caixas de seleção, escolhas) → “OK”. O plugin altera a camada atual (ou cria novas) e roda em um sandbox: sem acesso a arquivos, rede ou ao sistema, com limites de memória e tempo; tudo pode ser desfeito. “Plugins → Gerenciar plugins…” — a lista, remoção, erros e o log; “Abrir pasta de plugins” — `plugins/` na pasta de configurações. Como escrever o seu — [docs/36-plugins.pt.md](36-plugins.pt.md), exemplos — `plugins/examples/` no repositório.

<a id="chapter-20"></a>

## Arquivos e formatos

O formato de trabalho é `.sai2`: ele contém todas as camadas, máscaras, efeitos e (para nossa animação, marionete, camadas 3D e estilos) blocos próprios que o SAI 2 ignora e mostra o resto da imagem. PSD e OpenRaster com camadas são para troca, e PNG, JPEG e outras imagens são para publicação.

### Abas e arquivos recentes

Cada tela possui sua própria aba na parte inferior da janela, como no SAI: “Novo”, “Abrir” e “Criar tela a partir da área de transferência” abrem uma nova aba (uma tela vazia e intocada é substituída). Clique em uma aba para alternar para ela; o “X”, o botão central ou Ctrl+W (“Arquivo → Fechar”) a fecham, perguntando primeiro se há alterações não salvas. A recuperação de falha mantém uma cópia da tela ativa. A janela “Novo” lembra o último tamanho, também após uma reinicialização.

“Arquivo → Recentes” lista os últimos 10 arquivos abertos ou salvos.

### Janelas para abrir e salvar arquivos

**Visualizador de arquivos**, como no SAI: “Arquivo → Abrir/Salvar pelo Visualizador de Arquivos…”, e com “Usar sempre o explorador de ficheiros” marcado também os Abre e Salvar Como usuais. O caminho como uma cadeia de pastas, Explorador e Favoritos à esquerda, miniaturas de imagens à direita (`.sai2`, `.clip`, `.psd`, `.ora` e imagens; em cache na pasta de configurações). Botões: cima (Backspace), atualizar, nova pasta, renomear, excluir (para a lixeira no Linux), marcar a pasta atual como favorito; Visualizar (miniaturas ou lista), Ordenar (nome, data, tamanho), Tipo. Duplo clique abre; Enter é OK, Esc cancela.

“Abrir”, “Salvar como” e “Exportar…” mostram a janela do sistema: Explorador de Arquivos no Windows, o próprio diálogo do ambiente de desktop no Linux (KDE, GNOME). Sem um, aparece uma janela simples com o caminho do arquivo.

### Formatos de leitura e gravação

| Formato | Abrir | Salvar |
|---|---|---|
| `.sai` (PaintTool SAI 1) | Sim: camadas raster, pastas, opacidade e modos de mesclagem; camadas de traço e máscaras são ignoradas | “Salvar como” para `.sai2`, PSD ou OpenRaster; o original `.sai` não é sobrescrito |
| `.sai2` | Sim (Ctrl+O) | Ctrl+S, Shift+Ctrl+S (no mesmo formato que o SAI 2) |
| `.psd` | Sim (RGB e escala de cinza, 8 e 16 bits, máscaras de camada) | “Salvar como” ou “Exportar → PSD”: com camadas, pastas e modos |
| `.psb` | Sim (igual ao `.psd`) | “Salvar como” ou “Exportar → PSB”: documento grande do Photoshop, lados até 300.000 px |
| `.ora` (OpenRaster — Krita, GIMP, MyPaint) | Sim, com camadas e pastas | “Salvar como” ou “Exportar → OpenRaster”: camadas, pastas, modos e opacidade |
| `.png`, `.jpg`, `.bmp`, `.tga`, `.tiff`, `.webp`, `.qoi` | Sim, como uma camada única | “Arquivo → Exportar…” (imagem achatada; JPEG com qualidade 92, WebP sem perdas) |
| `.gsbrush`, `.gsbrushes` (pincéis próprios) | Sim: na biblioteca de pincéis | Clique direito em uma célula → “Salvar pincel…”, “Arquivo → Salvar conjunto de pincéis…” |
| `.sut`, `.bfps` (pincéis do Clip Studio Paint) | Sim: na biblioteca de pincéis | — |
| `.kpp`, `.bundle` (pincéis do Krita), `.gbr`, `.gih` (pincéis do GIMP), `.abr` (pincéis do Photoshop) | Sim: na biblioteca de pincéis | — |

### Salvar para outros programas

“Arquivo → Salvar com número” salva ao lado do arquivo sob o próximo número livre: `picture.sai2` → `picture_001.sai2`, `picture_009.sai2` → `picture_010.sai2`.

“Ajuda → Opções…” possui “PSD e PSB — 16 bits por canal”: o GrazySAI trabalha internamente com 15 bits por canal, e um arquivo de 16 bits mantém gradientes suaves sem degraus de 8 bits; um perfil sRGB está incorporado para que outros programas não interpretem a imagem como linear (verificado no Krita). O arquivo é perceptivelmente maior.

Os modos Brilho, Sombra, Sombra/Brilho, Queimar, Suavizar e Queimar/Suavizar do SAI não existem no PSD — normalmente são substituídos pelos modos do Photoshop mais próximos, e o aspecto muda ligeiramente. “PSD e PSB: manter o aspecto exato” escreve tais camadas como camadas normais contendo o resultado final (o que está sob a camada junto com ela): o aspecto é o mesmo, mas o modo não pode mais ser alterado em outro programa. Camadas dentro de pastas não passantes são escritas normalmente.

Máscaras de camada são escritas para `.psd`/`.psb` (não para `.ora`). Papel, efeitos de camada, estilos de camada e curvas não vão para `.psd` e `.ora` (a camada é escrita como pixels); outros programas mostram uma camada recortada em `.ora` como uma camada normal.

### Marca-d’água

“Arquivo → Marca d’água…” — texto (sua fonte e cor) ou uma imagem (PNG com transparência etc.), posição (um canto, o centro ou por toda a imagem), tamanho, opacidade, margem; uma prévia na imagem. Com “Adicionar na exportação de imagem…”, a marca vai para as exportações de imagem (PNG, JPEG, WebP, BMP, TGA, TIFF, QOI); ela nunca é escrita na própria imagem, `.sai2`, `.psd` ou `.ora`.

### Gravação do processo de desenho

Alguns clientes pedem prova de que você pintou a imagem pessoalmente. “Arquivo → Gravação do processo → Iniciar gravação” escreve cada passo (pincelada, preenchimento, alteração de camada, desfazer) em um arquivo ao lado da imagem: `picture.sai2` → `picture.sai2.gsrec`. Até que a imagem seja salva, a gravação fica na pasta de configurações (`recordings`) e se move ao lado da imagem na primeira salvaguarda. A barra de status mostra um “● REC” vermelho e o tamanho da gravação. Abrir uma imagem que possui uma gravação continua-a automaticamente (a menos que tenha sido parada pelo menu).

“Exportar vídeo…” cria uma reprodução acelerada de todo o processo como um PNG animado (abre-se em um navegador web): duração, quadros por segundo, tamanho do quadro, tempo para mostrar a imagem finalizada no final. Em “Ocultar camadas” marque as camadas que não devem aparecer no vídeo (imagens de referência, guias) — isso funciona também para camadas excluídas ao longo do caminho (mas se uma camada excluída foi mesclada em uma visível, seu conteúdo aparece no vídeo junto com ela). “Marca-d’água” coloca a marca de “Arquivo → Marca d’água…” em cada quadro. Com uma senha, o vídeo vai para um zip com criptografia AES-256: abra-o com 7-Zip, WinRAR ou Keka (o Explorador de Arquivos do Windows não consegue abrir tal zip).

O próprio arquivo `.gsrec` mantém todas as camadas, incluindo as ocultas — dê aos clientes apenas a exportação. Layout de arquivos — `docs/40-recording.pt.md`.

<a id="chapter-21"></a>

## Conversor (GrazySAI Convert)

Um programa separado ao lado do GrazySAI: `GrazySAI-Convert` (`GrazySAI-Convert.exe` no Windows). Converte um lote de arquivos: arraste arquivos para a janela (ou use “Adicionar arquivos…”), escolha o formato de destino para imagens, modelos 3D e `.clip`, e pressione “Converter”. Os resultados vão ao lado dos originais ou para uma pasta escolhida; o original nunca é sobrescrito (um conflito de nome adiciona “-converted”, nomes iguais dentro de um mesmo lote recebem “-2”, “-3”).

- **Imagens**: lê SAI 2, Clip Studio Paint `.clip`, PSD, PSB, OpenRaster, PNG, JPEG, BMP, TGA, TIFF, WebP, QOI; grava SAI 2, PSD, PSB, OpenRaster (com camadas) e PNG, JPEG, WebP, TIFF, BMP, TGA, QOI (achatado). PSD e OpenRaster não suportam estilos de camada (contorno, sombra, brilho), então são gravados como pixels, como “Aplicar estilo”; o próprio pintor agora os salva da mesma forma. Camadas raster, pastas e propriedades comuns de camada do CLIP são importadas. Um modelo 3D incorporado é adicionado como uma camada separada, oculta e editável: oculte a camada de pré-visualização superior e mostre a camada 3D para editar o modelo e a câmera. A visão original da câmera e outros objetos sem raster decodificado usam a pré-visualização incorporada. O arquivo fonte `.clip` permanece intacto; salve seu trabalho como `.sai2`.
- **3D a partir de `.clip`**: selecione `obj` ou `glb` no seletor “.clip →”. O conversor extrai malhas reais, nós, transformações de partes e cores de materiais; OBJ também grava um arquivo `.mtl`. A versão 2 de `catalog_object` incorporado foi verificada. A pose e a visão da câmera do Clip Studio, além de texturas de outras variantes de objeto 3D, ainda não são transferidas.
- **Modelos 3D**: lê glTF/GLB, VRM, OBJ, FBX, PMX, COLLADA; grava GLB (nós, esqueleto, morfing, texturas, cores de materiais) e OBJ com MTL e texturas PNG (apenas a malha em sua pose de repouso: OBJ não possui esqueleto ou morfing). Animações não são transferidas — o modelo sai em sua pose de repouso. Materiais mantêm cor, textura, corte alfa e bidirecionalidade. Arquivos `.blend` não podem ser lidos: exporte glTF, FBX ou OBJ do Blender primeiro, depois converta (por exemplo, para GLB para Cinema 4D, que lê glTF e OBJ). A saída foi verificada importando em Blender 5.2; não foi testada no Cinema 4D.

Sem janela: `GrazySAI-Convert --to psd [--out FOLDER] FILES…` (para modelos e CLIP 3D incorporado, use `--to glb` ou `--to obj`); o código de saída é 1 se algum arquivo falhar.

<a id="chapter-22"></a>

## Personalização

Tudo que torna o programa seu: opções, atalhos, pesquisa de comandos, acesso rápido, ações automáticas, ativos, placa de vídeo e recuperação.

### Opções

“Ajuda → Opções…”, como no SAI: propriedades da camada ao clicar com o botão direito, zoom invertido no scroll da roda, atalhos de tamanho do pincel por um quarto, ferramenta temporária, troca de cor e função enquanto uma tecla é pressionada (limiar em ms), retorno à ferramenta anterior ao pressionar sua tecla novamente, proteção contra movimentos acidentais de camada após atalhos Ctrl/Alt, memória de histórico e intervalo de cópia de recuperação. “Clique com o botão direito no canvas abre uma paleta” (desativado por padrão): cores recentes, amostras e pincéis de grade aparecem no cursor — clique para selecionar, Esc ou um clique em outro lugar fecha. Também há “Curva de pressão da caneta”: dois pontos no gráfico alteram como o pincel responde à pressão (acima da linha — mais suave, abaixo — mais firme); “Linear” restaura a pressão como é. Afeta o stylus, não o mouse.

### Atalhos de teclado

As teclas podem ser reatribuídas: “Janela → Atalhos de teclado…” ou “Ajuda → Teclas…” (95 ações: arquivos, edição, área de transferência, visualização, painéis, ferramentas; pesquisar por nome) — clique na tecla de uma ação e pressione a nova combinação (Esc — cancelar; a tecla é retirada de outra ação se estava em uso); “Como no SAI” restaura todos os padrões. As atribuições são salvas nas configurações. Qualquer ferramenta de grade também pode ter sua própria tecla em sua “Propriedades…” (clique com o botão direito na ferramenta), como o Atalho de Teclado do SAI; ela prevalece sobre a geral. Os padrões estão abaixo.

| Teclas | Ação |
|---|---|
| Ctrl+Z / Ctrl+Y (Shift+Ctrl+Z) | Desfazer / refazer |
| Ctrl+S / Shift+Ctrl+S | Salvar / salvar como |
| Ctrl+C / Ctrl+X / Ctrl+V | Copiar / recortar / colar como nova camada |
| Ctrl+B | Criar canvas a partir da área de transferência |
| `[` / `]` | Tamanho do pincel para baixo / para cima |
| Ctrl+`+` / Ctrl+`−` | Zoom |
| N, B, V, C, E | Lápis, aerógrafo, pincel, água, borracha (em uma camada de traço: N — caneta, E — borracha de traço) |
| I, P | Em uma camada de traço: editar, pressão |
| M, L, W | Retângulo, laço, varinha mágica |
| Ctrl+A / Ctrl+D / Ctrl+H | Selecionar tudo / deselecionar / ocultar o contorno |
| Delete / Alt+Delete | Apagar / preencher (dentro da seleção) |
| F / Ctrl+E | Transferir para baixo / fundir para baixo |
| Ctrl+T, Enter, Esc | Transformar, aplicar, cancelar |
| Ctrl + setas (com Shift — por 10) | Cortar a seleção e movê-la (sem seleção — a camada) |
| Alt + setas (com Shift — por 10) | Mover o contorno da seleção (sem seleção — a camada) |
| Ctrl+`[` / Ctrl+`]` | Trazer a camada para frente / enviar para trás |
| Shift+Ctrl+`[` / Shift+Ctrl+`]` | Trazer a camada para o primeiro plano / enviar para o último plano |
| Alt+`[` / Alt+`]` | Selecionar a camada acima / abaixo |
| Alt+`\` | Abrir ou fechar a pasta da camada |
| Ctrl + clique no ícone de olho de uma pasta | Marcar a pasta: os comandos “Mostrar/ocultar a pasta marcada” e “Mostrar só a pasta marcada” (com teclas atribuíveis) atuam sobre ela sempre que a camada atual estiver dentro dela |
| Ctrl + arrastar | Mover a camada ou a seleção |
| Ctrl+U | Matiz e saturação |
| Ctrl+R | Mostrar ou ocultar a régua |
| Shift+PageUp / Shift+PageDown / Shift+Home / H | Rotacionar a visualização / resetar / espelhar a visualização |
| X | Trocar cor principal e cor de fundo |
| Alt + clique | Pipeta de cor |
| Espaço + arrastar | Deslocar a visualização |

### Pesquisa de comandos, acesso rápido e espaços de trabalho

- **Pesquisar comandos…** — Ctrl + Shift + P ou “Janela → Pesquisar comandos…”: digite parte de um nome (comandos de atalho, filtros, camadas de correção, janelas, suas ações automáticas), Enter ou um clique executa, as setas selecionam.
- **Acesso rápido** — “Janela → Acesso rápido”: um painel flutuante de botões para qualquer comando. “+” adiciona um comando através da pesquisa; um clique direito em um botão oferece “Para a esquerda”, “Para a direita”, “Remover”; “…” — novo conjunto, excluir, nomear o conjunto. Podem existir vários conjuntos, escolhidos da lista.
- **Espaço de trabalho** — “Janela → Espaço de trabalho → Salvar o atual…”: lembra o layout: quais painéis estão visíveis e onde, painéis separados, escala da interface, tema escuro, acesso rápido; escolher uma área de trabalho no mesmo menu a restaura.
- Seus próprios atalhos — “Janela → Atalhos…”; botões do stylus — nas configurações (“Tablets”).

### Ações automáticas

“Janela → Ações automáticas…” (como Auto Actions do Clip Studio e Actions do Photoshop): “Nova ação” inicia a gravação imediatamente — use comandos de menu (filtros com suas configurações, camada, tela e comandos de seleção, novas camadas e camadas de correção, preenchimento), depois “Parar”. “Executar” (ou um duplo clique na ação) repete os passos — a partir do passo selecionado ou do início; toda a ação é desfeita em um único passo. Os passos podem ser desativados com sua caixa de seleção, movidos, duplicados ou excluídos; ações podem ser duplicadas e renomeadas. Pintura, troca de ferramentas e desfazer não são gravados. Conjuntos de ações são arquivos `.gsact` na pasta `actions` das configurações do programa — você pode enviá-los a outra pessoa.

### Gerenciador de recursos

“Janela → Gerenciador de recursos…” (desde SAI 2 2020+):
- **Conjuntos de amostras** — várias paletas de amostras; troque-as também com a lista acima das amostras.
- **Rascunhos** — salve o bloco de rascunho atual sob um nome, abra um salvo.
- **Papel de camada, formas de pincel, texturas de pincel, pontas e formas de dispersão** — seus próprios arquivos desses tipos: renomeie, exclua, coloque em grupos. “Novo a partir da camada atual” cria um recurso a partir da parte selecionada da camada ou de tudo desenhado: preto sobre branco, branco sobre preto ou por transparência; uma ponta ou forma de dispersão também pode ser criada como “Em cores (ARGB)”: tal pincel pinta as cores da imagem em vez da cor principal (um arquivo marcador vazio `<name>.argb` fica ao lado da imagem).

### Placa de vídeo

Em laptops com duas GPUs o Windows escolhe a integrada para novos programas. O GrazySAI solicita a dedicada (NVIDIA ou AMD), então a tela e os grandes pincéis são mais rápidos. Você pode sobrescrever isso nas configurações do driver ou em “Configurações → Exibição → Gráficos”. No Linux escolha a GPU dedicada no lançamento: `DRI_PRIME=1 GrazySAI` (Intel/AMD), `__NV_PRIME_RENDER_OFFLOAD=1 __GLX_VENDOR_LIBRARY_NAME=nvidia GrazySAI` (NVIDIA).

### Configurações e recuperação

- **Opções** são salvas ao sair e restauradas ao iniciar: pincéis, cores, estabilizador, tolerância da varinha mágica, idioma da interface. Onde ficam:
  - Windows: `%APPDATA%\GrazySAI\`;
  - Linux: `~/.config/GrazySAI/`.
- **Recuperação**:
  - a cada 3 minutos, caso houvesse alterações, o GrazySAI salva uma cópia do canvas em segundo plano;
  - se o programa fechar de forma anormal, ao iniciar novamente ele oferece a recuperação do trabalho;
  - a causa de um crash é escrita no arquivo `crash.log` na mesma pasta — anexe-o a um relatório de bug no GitHub.

<a id="chapter-23"></a>

## Glossário

| Termo | Significado |
|---|---|
| `.sai2` | Um arquivo de imagem com camadas; o mesmo formato do SAI 2 |
| Cel | Um quadro de animação — uma camada dentro de uma pasta de animação |
| Onion skin | Quadros vizinhos exibidos sob o atual, semitransparentes: você vê de onde e para onde o desenho se move |
| Pin | Um ponto em uma marionete pelo qual você arrasta a imagem |
| Caneta de pixel art | Um pincel sem suavização ou bordas suaves: um ponto está ou não está |
| Tolerância | Quanto uma cor pode diferir da selecionada para ser considerada “a mesma” (pincel mágico, balde) |
| Fonte de seleção | Uma camada cujas cores o pincel mágico e o balde levam em conta junto com a atual |
| Orla | Um efeito de camada: a tinta engrossa ao longo da borda, como aquarela |
| Key, mark | Um quadro onde uma posição ou cel é fixada; entre as chaves o movimento é suave |
| Máscara de camada | Um “estêncil” invisível de uma camada: preto na máscara esconde a imagem, branco a mostra |
| Pression | Com que força o pincel é pressionado; controla o tamanho e a densidade de um traço |
| Tip | A imagem de que um pincel constrói um traço |
| Pass-through folder | Uma pasta cujas camadas se misturam ao que está sob a pasta como se a pasta não existisse |
| Máscara de recorte | Uma camada mostra apenas dentro da camada abaixo dela (máscara de recorte em outros programas) |
| Rasterize | Transformar uma linha, forma, texto ou camada 3D em pixels comuns |
| Espaço de trabalho | Um arranjo de painéis salvo que você pode restaurar com um clique |
| Dispersão | Um pincel que espalha muitas formas ao longo de um traço |
| Brush grid | As células com ferramentas na coluna de ferramentas |
| Estabilizador | Suavização: quanto maior o número, mais suave a linha e mais ela atrasa atrás do pincel |
| Camada de correção | Camada sem pixels que recolora tudo o que está abaixo dela (níveis, matiz, mapa de gradiente, …) |
| Camada de traço | Camada onde o pincel desenha curvas com nós em vez de pixels |
| Estilo de camada | Contorno, sombra, brilho, sobreposição de cor: calculado ao ser exibido, os pixels da camada não mudam |
| Tela | Área de trabalho de uma imagem; cada imagem possui sua própria tela e aba |

<a id="chapter-24"></a>

## Diferenças em relação ao SAI

Uma comparação detalhada por recurso está em [docs/32-sai-comparison.md](32-sai-comparison.md). Os principais pontos:
- a régua de perspectiva é nossa própria (1–3 pontos de fuga, não uma camada, sem grade) e não é salva;
- Water Color com “Amplify Density” foi ajustado às medidas, não extraído do código do SAI;
- os marcadores de pasta para visibilidade não são salvos no arquivo;
- os filtros além dos três operacionais do SAI 2017 são nossos, como no Clip Studio Paint.

<a id="chapter-25"></a>

## Solução de problemas

Reporte um bug na página [Issues](https://github.com/grazyping/GrazySAI/issues) (em inglês ou russo):
- o que você fez;
- o que você esperava e o que aconteceu;
- a versão do GrazySAI (no título da janela) e o sistema (Windows ou Linux).

Se possível, anexe o arquivo ou uma captura de tela.

**Auto-teste.** `GrazySAI --self-test report.txt` (no Windows: `Start-Process -Wait .\GrazySAI.exe "--self-test report.txt"` no PowerShell) verifica sem abrir janela o que depende do sistema: as pastas temporária e de configurações, a escrita e leitura de todos os formatos (com nomes de arquivo não latinos), SQLite para pincéis do CSP, pontas de pincel e fontes do sistema. O resultado são linhas OK/FAIL no relatório (sem nome de arquivo — `self-test.txt` na pasta de configurações); seus arquivos não são tocados. Anexe o relatório a um bug report.

### Perguntas frequentes

- **A janela desenha com glitches, piscas ou o programa trava ao iniciar devido ao driver de vídeo.** As configurações podem alternar o desenho: “Desenhar com Vulkan / DirectX 12 (requer reinício)”. No Windows, o OpenGL é o padrão porque Vulkan / DirectX 12 podem aumentar a latência do pincel com alguns drivers; a caixa de seleção ativa o renderizador alternativo. Permanece ativada por padrão em outros sistemas. A imagem permanece idêntica, apenas a forma como a janela chega à tela muda; o próprio canvas não fica mais rápido, mas a pré-visualização do desfoque Gaussiano e da máscara de nitidez não afiada roda na placa gráfica (várias vezes mais rápido em 4K com raio grande); o resultado de “OK” ainda é calculado pela CPU, portanto não depende da placa. Se tal inicialização falhar, o programa retorna ao OpenGL por conta própria. A versão para Windows 7 e 8 não possui DirectX 12, apenas Vulkan se o driver o suportar.
- **Sem pressão do pincel.** A barra de status indica a origem da pressão: “pincel” ou “mouse”. No Windows, ative o Windows Ink no driver do tablet (ou WinTab nas configurações do programa); no Linux, a pressão é lida diretamente.
- **O pincel não pinta nada.** Verifique na ordem: a camada não está oculta ou travada; uma camada comum está selecionada (em camadas de linha, forma, texto e 3D não é possível pintar com pincel — primeiro “Camada → Rasterizar camada”); não há seleção em outro lugar (o pincel pinta apenas dentro dela); em uma camada com máscara, não está pintando na máscara; a pressão não está abaixo do “Pressão mínima” nas opções.
- **Um painel desapareceu.** Talvez a tecla Tab tenha sido pressionada (ela esconde todos os painéis) — pressione-a novamente. Caso contrário, “Janela → mostrar”; com painéis acopláveis, “Janela → Redefinir disposição dos painéis”.
- **O programa é lento em um canvas grande.** Verifique a placa gráfica (o capítulo “Placa de vídeo”: laptops precisam da dedicada) e a memória de histórico em “Ajuda → Opções…”.
- **Um arquivo não abre.** Os formatos legíveis estão listados em “Arquivos e formatos”. Um arquivo corrompido não trava o programa, mas exibe uma mensagem; anexe tal arquivo a um relatório.
