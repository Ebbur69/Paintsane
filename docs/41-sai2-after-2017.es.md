# Lo que SAI 2 ganó después de 2017: análisis y plan

[English](41-sai2-after-2017.en.md) | [Русский](41-sai2-after-2017.md) | [Українська](41-sai2-after-2017.uk.md) | [Deutsch](41-sai2-after-2017.de.md) | [Français](41-sai2-after-2017.fr.md) | **Español** | [Português](41-sai2-after-2017.pt.md) | [日本語](41-sai2-after-2017.ja.md) | [中文](41-sai2-after-2017.zh.md) | [한국어](41-sai2-after-2017.ko.md)

Reunido el 21.10.2026. El usuario dibuja en la build 2017-01-19; lo nuevo de las builds más
recientes — « ya después ». Este documento es un plan: el trabajo sigue sus pasos, cada paso es una
versión propia.

## Fuentes

| Fuente | Lo que da |
|---|---|
| Historial de cambios de las builds oficiales (`history.txt` 2026-07-02b y Alpha 2026-10-11) | qué apareció y cuándo, en las palabras del autor |
| Builds oficiales 2026-07-02b y Alpha 2026-10-11 (del sitio, `~/codex/refs/sai-official/builds/`) | comprobación en vivo: sin licencia funciona todo salvo abrir y guardar archivos; el resultado se captura por el portapapeles (imagen) |
| Inscripciones y nombres de los parámetros en esas builds | la composición de los parámetros de cada herramienta |
| Análisis propio de la oficial 2026-07-02b en Ghidra (`~/.claude/skills/ghidra-re`), si hace falta una fórmula | solo entender, escribir — el propio |

Reglas (repositorio público): en los documentos y el código no hay direcciones de SAI, ni su código,
ni capturas; la parte bajo licencia no se analiza; la comprobación en vivo — solo con las builds
oficiales, pantalla oculta, prefijo Wine propio.

## Comprobado en vivo (21.10.2026)

- **Builds.** 2026-07-02b: en la lista de herramientas creables — pluma de efectos, dispersión,
  desenfoque, difuminado, bote de pintura, degradado; grupos « Basic / Binary / Artistic (óleo,
  gouache, tiza) / Ver.1 Like (entre ellos Canvas + Acrylic, Paper + Acrylic, Crayon) ». **« Relleno
  de lazo » no está ahí — solo está en Alpha 2026-10-11.** **« Liquify » no está en ninguna** (solo
  el nombre por dentro) — el punto 6 pasa al final.
- En Alpha, la transformación tiene modos nuevos **Lattice** y **Mesh** (división de malla 2×2…,
  superposición « Overwrite / Blend ») — deformación por malla; se puede tomar en vez de « Liquify
  ».
- **Relleno de lazo (Alpha):** contorno — a mano / por polígono / ambos; suavizado del borde;
  « Seleccionar zona cerrada » — transparente / transparente con tolerancia / color similar /
  opaca, « Rango de transparencia », « Reducir huecos », **« Tolerancia de huecos », px**, fuente —
  capa actual / indicada / toda la imagen, « Ancho de extensión », px, « No tocar lo rellenado »,
  « A través de la selección ». Sin zona cerrada — simplemente rellena lo contorneado (borde
  suavizado de 1 px). Con ella — rellena solo las zonas **que no tocan el borde del contorno**: un
  aro con una ruptura de 52 px en la tolerancia 0 no se rellenó en absoluto, en la tolerancia 60 el
  interior se rellenó, la ruptura se cerró con **un segmento recto entre los extremos de la línea**,
  el relleno llega al borde exterior de la línea.
- Ventana « Nuevo lienzo » (Alpha): plantillas (cambiar, añadir), « Modo de color » (RGB y otros).
- Sobre los parámetros del pincel — una muestra de trazo (confirma el punto 8).
- **Desenfoque (1.0.41):** el mismo desenfoque que la acuarela, pero sin pintura; huella 0,93 del
  tamaño, anchura 50 % — 0,88 de su tamaño; perfiles a 50 y 100 px — hasta 4–7 niveles en el medio,
  hasta 16 cerca del borde.
- **Difuminado (1.0.42):** en SAI — desplazamiento de píxeles a lo largo del recorrido del pincel
  (la banda se desliza en el medio del trazo ~½ del camino recorrido, ~¼ a 10 px del medio, apenas
  en el borde) con difuminado. Aquí — modelo « desplazamiento bajo la huella de una fracción del
  paso + reserva que acompaña al pincel » (0,87 del tamaño; 0,83 / 0,22 / 0,7), elegido por busca;
  hasta ~30 niveles cerca del borde de la mancha. « Entintado » no comprobado.
- **Simetría circular:** « División » N con « Simetría lineal » — N ejes y 2N copias, sin ella N
  rotaciones; el primer eje es la vertical por el centro.
- **Dispersión (Scatter):** por defecto 50 px, tamaño mín. 50 %, dureza 100 %, paso 25 %, forma —
  círculo simple, una forma por paso. Hoja de 8 trazos con ratón (tamaño 10, paso 201 %):
  « Dispersión » S — desplazamiento transversal al trazo uniformemente hasta ±S·tamaño (en 201 % —
  ±20 px, σ 11,5–11,8); « En todas las direcciones » — también longitudinalmente, de forma
  independiente (cuadrado); « Por Gauss » al 99 % — σ 4,4 (≈ 0,44·S, bordes hasta ±1,3·S);
  dispersión de tamaño 100 % — factor 1 − u (diámetro medio por pintura 4,0 de 8,5); número 2 con
  dispersión 100 % — en media 1,5 formas, en 1 la dispersión no actúa; dispersión de tinte 100 % —
  por todo el círculo, de brillo 100 % — ±100 % con recorte (la mitad de las formas blancas se
  queda blanca). Modo « Ángulo según »: ninguno / auto / dirección de la pluma.
- **Pluma de efectos:** modo de la lista de modos de capa; « Multiplicar » con rojo (252, 0, 0)
  sobre lo mismo — 249, sobre transparente — pintura ordinaria. Aquí — fórmula del modo de capa con
  la cobertura del trazo como opacidad.
- **Deformación por malla (Alpha 2026-10-11):** en la transformación — « Retícula » y « Malla »,
  « división » 2×2, 3×3, 4×4, 5×5 o propia, « superposición » encima / mezclar. « Retícula » — las
  líneas entre los nodos son rectas, la imagen no llega al nodo: en 2×2 el desplazamiento del nodo
  central de (60, 40) lleva el centro de la imagen exactamente de (15, 10), es decir ¼ — es una
  spline cuadrática por los nodos; en 3×3 la imagen sigue al nodo ~0,4–0,5 y se atenúa hacia los
  bordes lejanos (aquí — spline B cuadrática con extremos fijados de los desplazamientos de los
  nodos, a unos píxeles de diferencia). « Malla » — líneas a través de los nodos, la imagen pasa por
  el nodo (aquí — spline Catmull-Rom sobre los desplazamientos de los nodos; SAI parece dividir los
  segmentos por la longitud de las cuerdas — las mitades izquierda y derecha no se curvan igual,
  aquí simétricamente).
- **Pestaña Binary (2026-07-02b):** « BinPen », « PixArt Pen », « Eraser », « SelPen », « SelErs »,
  « Bucket » binarias. En la pluma de píxeles — 1 px, tamaño mín. 0 %, « Opacity » 255, algoritmo
  « Simple (sin presión) », cuentagotas « Normal / Layer ARGB »; en la goma binaria — 50 px,
  « Simple ». Los puntos de la pluma de píxeles en los tamaños 1…20 — un círculo de puntos cuyos
  centros están dentro del círculo del tamaño, el tamaño redondeado a entero (2,3 → 2, 2,6 → 3,
  3,5 → 4; 9 → 69 puntos, 20 → 316) — coincide con nuestra pluma binaria punto por punto. El
  cuentagotas « Layer ARGB » no está hecho aquí.
- **Cosas del pincel (según las líneas SAI 2024):** « Minimum Pressure for Brush Stroke » en los
  ajustes (« amortigua la sensibilidad a la subida de presión »); « Anti-Hook » en « Diversos » del
  pincel (« longitud de los ganchos cortados en ambos extremos del trazo », en puntos de pantalla);
  « Anti-Ripple for Flatten Brush » (« amortigua la onda cerca del pincel plano más grande ») —
  comprobado con SAI 2026 en vivo (1.4.0): la casilla está marcada por defecto; Aerógrafo 100 px del
  escalón más plano, trazo en diagonal — sin la casilla el borde ancho de ~4 px ondula (dispersión a
  lo largo del trazo 6 niveles de 240), con la casilla el borde es más firme y casi plano (0,8).
  Nuestro borde (máscara del trazo cerca del escalón más duro desde 20 px) coincide con « activado »
  a 1–2 niveles de diferencia (dispersión 2,5), por eso no hay casilla propia: desactivada solo
  devolvería la onda.
- **Plantillas de lienzo y « memorizar ajustes »:** ventana « Nuevo lienzo » de SAI 2026 — lista de
  plantillas (« 512 × 512 - 72ppi » y otras) con los botones « cambiar » y « añadir »; en las
  herramientas SAI 2020+ — « Reserve Current Settings » / « Restore Reserved Settings » (aquí — en
  el menú de la celda de herramienta, con deshacer del retorno).
- **Reglas (2017-11-24):** menú « Ruler » de SAI 2026 — Straight, Ellipse, Parallel Lines,
  Concentric Ellipse, Vanishing Point. Mostrar una regla bajo Wine no salió (errores « Windows
  function call failed »), así que el comportamiento — según el sentido de los nombres: paralelas —
  el trazo va recto paralelo a la regla desde el punto de inicio, concéntricas — según una elipse
  con el mismo centro y la misma forma por el punto de inicio, punto de fuga — según un rayo hacia
  el punto. Comparar en un Windows real.
- **Gestor de recursos (según las líneas SAI 2024):** « Asset Manager » — juegos de muestras,
  bocetos, papel de la capa, formas de pincel, formas de dispersión, texturas de pincel,
  herramientas propias para capas; grupos con « [ Unorganized ] »; recurso nuevo — « Black on White
  BG », « White on Black BG », « Layer Image (A only) », « Layer Image (ARGB) ». Aquí — todo salvo
  las herramientas propias por tipos de capa; ARGB — desde 1.4.0 (la huella deposita sus propios
  colores).
- **Cosas 2026 (punto 13):** hecho el suavizado en el lazo, la conversión del lienzo en grises con
  aviso, la lista de lienzos en el menú « Ver », vaciar « Recientes »; el modo de operación de
  selección ya estaba en la barra. « Reducir huecos en las puntas » en la varilla y el relleno hecho
  en 1.4.0 según la comprobación en vivo: funciona con la « Tolerancia de huecos » y completa las
  puntas de las líneas que se estrechan.
- **Paso de control (punto 1) hecho.** La hoja de lápiz (5 durezas × tamaños 1–100, trazo 20,
  densidad 100, ratón) en 2026-07-02b contra la misma hoja 2017: en las durezas medias las huellas
  2026 llevan 20–35 % menos de pintura y son 10–15 % más pequeñas de diámetro (escalón 50 %); los
  trazos 20 px son casi los mismos (21 = 21 px, el más blando 23 contra 27). La lista de tamaños es
  otra: 1 → 1,5 → 2 → 2,3 → 2,6 → 3 (en 2017: 1 → 1,3 → 1,6 → 2 → 2,5 → 3). Conclusión: las
  herramientas nuevas se miden respecto al trazo 2026; los pinceles existentes no tocan. La hoja se
  guarda fuera del repositorio.
- Cuidado: un prefijo Wine nuevo apunta a los verdaderos « Documentos » del usuario — las referencias
  se sustituyen por carpetas propias justo después de crear el prefijo.

## Grandes restricciones

1. **Los archivos deben seguir abriéndose en SAI 2017.** Lo nuevo no se escribe en los bloques
   propios de SAI. En 2026 la regla simétrica es un tipo de capa aparte, los trazos binarios de la
   capa de trazo — por dentro de `liwk`; ninguno de los dos se escribe así. Las herramientas — en
   los ajustes y `.gsbrush`; el estado del dibujo — en sus propios bloques (como `gs3d`/`gs3a` de
   la capa 3D, comprobado en el SAI del usuario).
2. **El motor de pinceles 2026 no es el de 2017.** Se reajustó (valores por defecto « Pinceles »
   2026-07-12, estrechamiento de pinceles Ver.1 2026-09-20 y otros). Las herramientas nuevas —
   **tipos aparte**; las existentes (lápiz, pincel, acuarela, marcador…), comprobadas contra 2017,
   no cambian. Antes de toda comprobación — paso de control: los mismos trazos de lápiz, de pincel
   y de acuarela en 2026-07-02b contra nuestras hojas 2017; las herramientas nuevas se miden
   respecto al trazo base 2026.
3. **La comprobación — por guion, no por clics.** Las hojas de prueba se dibujan con la pluma
   virtual (`crates/virtual-tablet`), el resultado se toma del portapapeles; las capturas — solo
   para las ventanas y los valores por defecto.

## Lo que ya hay

| Qué | Dónde aquí | Estado |
|---|---|---|
| Pluma binaria (2016) | `crates/paint-brush/src/lib.rs:100` | presente |
| Pluma y goma de selección (2020) | `crates/paint-brush/src/lib.rs:103` | presente |
| Corte de selecciones Alt+Shift (2019-07-28) | `crates/paint-core/src/selection.rs:17` | presente |
| Historial de colores (2020-01-07) | `crates/paint-app/src/main.rs:1142` | presente |
| Boceto (2017-08-15) | `crates/paint-app/src/main.rs:590` | presente |
| Modos Linear Burn/Dodge/Light | `crates/paint-core/src/blend.rs:18` | presente |
| Shift + presión — recta desde el final del trazo anterior | `crates/paint-app/src/main.rs:4167` | presente; Shift **tras** el inicio del trazo (2026-09-15) — no |
| Simetría | `crates/paint-app/src/main.rs:1361`, `crates/paint-core/src/stroke.rs:14` | solo 2 ejes por el medio; en SAI — línea/punto, hasta 20 partes |
| Reglas | `crates/paint-app/src/ruler.rs:28` | recta, elipse, perspectiva; líneas paralelas, elipses concéntricas, punto de fuga — no |
| Restauración tras fallo, historial en disco | presente | presente |
| Corte de « ganchos » | `crates/paint-core/src/vectorize.rs:127` | solo constante, en la pluma de trazo; el ajuste (2018-04-28) no |
| Muestra de trazo | solo en el taller (`paint-studio`) | no en el programa (en SAI desde 2018-09-17) |
| Desenfoque | filtro `crates/paint-core/src/filters.rs:219`, desenfoque de la acuarela | la herramienta « Desenfoque » no existe |
| Mezcla sin pintura con presión débil | `crates/paint-core/src/mix.rs:331` | base para el « Difuminado » |
| Plantillas de tamaños de lienzo (2018-04-28) | ventana « Nuevo lienzo » — solo anchura y altura | no |

## Lo que falta: análisis punto por punto

Para cada uno: qué hace SAI (fecha según el historial), qué tenemos, cómo hacerlo, dónde se guarda,
qué medir, aceptación, coste (D ≈ un día de trabajo, aproximadamente).

### 1. Relleno de lazo (Lasso Fill)
- SAI: contornear una zona — se rellena de color (mencionado en el historial 2026-08-13; se crea
  como herramienta). **Primero comprobar** en 2026-07-02b que se puede crear y qué ajustes tiene.
- Aquí: el lazo de selección y el relleno existen — unir: contorno del lazo → máscara → relleno con
  borde.
- Almacenamiento: la herramienta en los ajustes. Medir: el borde (suavizado), el relleno sobre
  transparente.
- Aceptación: la hoja de prueba coincide con SAI 2026 en el borde (±2/255). Coste: 1 D.

### 2. Herramienta « Desenfoque » (Blur, 2020-01-07)
- SAI: un pincel que desenfoque debajo; parámetros « Fuerza del desenfoque según la presión »,
  « Ancho del desenfoque ».
- Aquí: el desenfoque de la acuarela (`blur_pressure`) y el filtro gaussiano — tomarlos de base.
- Almacenamiento: tipo de herramienta nuevo en `.gsbrush` (versión de formato +1). Medir: el perfil
  de desenfoque de un escalón a distintas presiones y anchos. Aceptación: perfil ±3/255. Coste: 2 D.

### 3. « Difuminado » (Smudge, 2017-11-22)
- SAI: arrastra la pintura del lienzo; parámetros « Entintado » y « Presión sin tinte » (rango de
  presión donde solo difumina).
- Aquí: la mezcla en `mix.rs` (ya hay « presión débil — solo difumina »).
- Almacenamiento: tipo nuevo en `.gsbrush`. Medir: un trazo a través de bandas de color a 3
  presiones.
- Aceptación: la longitud de la « cola » y el color ±5/255. Coste: 2–3 D.

### 4. Simetría: línea y punto, hasta 20 partes (2019-07-28)
- SAI: regla de simetría — centro y ángulo, en espejo según la línea o por rotación alrededor del
  punto, 2–20 partes; actúa sobre todos los pinceles (desde 2024-02-22 — también sobre curvas,
  rectas).
- Aquí: dos ejes por el medio del lienzo (`Mirror`).
- Cómo: generalizar `Mirror` a « centro, ángulo, N, espejo sí/no »; tiradores en el lienzo como en
  la regla.
- Almacenamiento: en su propio bloque de dibujo (SAI 2017 no lo ve); **no** como capa de SAI. Medir:
  solo la geometría (rotación/reflejo de los puntos). Aceptación: 20 partes, las huellas coinciden
  con la rotación a 0,5 px de diferencia; el modo sin costuras no se rompe. Coste: 2 D.

### 5. Pincel de dispersión (Scattering, 2018-09-17 y 2019-05-18) y pluma de efectos (Effect Pen, 2019-05-18)
- SAI: un pincel de dispersión propio — las formas se dispersan alrededor del trazo; parámetros:
  tamaño y dispersión del tamaño, ángulo y su dispersión, relación de lados y dispersión, número por
  vez y su dispersión, paso, densidad, dureza, difusión, « por Gauss », « en todas las direcciones
  », coordenadas enteras, dispersión de tinte, de saturación, de brillo y « color principal → color
  de fondo », « a cada forma o al trazo », modo de superposición como modo de dibujo. La pluma de
  efectos — el trazo se superpone según el modo de la capa.
- Aquí: las formas-imagen (`Tip`), la dinámica con azar, los modos de superposición — la base está.
- Almacenamiento: tipos nuevos en `.gsbrush`; parámetros — según los nombres de SAI. Medir: la
  distribución (cientos de huellas en la hoja, histogramas de las distancias y los ángulos), las
  dispersiones de color.
- Aceptación: las distribuciones coinciden por la media y la dispersión (±10 %); la pluma de
  efectos — píxel a píxel con los modos ±3/255. Coste: 4–5 D.

### 6. « Liquify » (Liquify)
- En el historial **no está** entre lo nuevo; solo el nombre de la herramienta. **Primer paso** —
  comprobar en 2026-07-02b si se crea y qué modos tiene. Si está oculto o no terminado — el punto
  baja al final; no prometemos modos mientras no los hayamos visto.
- Cómo (si los hay): retícula de desplazamientos, pincel « empujar / girar / presionar / inflar /
  restaurar » — según lo que resulte en SAI; vista previa sin escribir en el historial, el resultado
  — un solo paso.
- Coste: 3–4 D tras la comprobación.

### 7. Pluma de píxeles y gomas binarias, pluma y goma de selección (2020-01-07)
- SAI: « Pluma de píxeles » (antes « Pluma binaria »), goma binaria, pluma y goma binarias de
  selección — sin suavizado, exactamente al píxel.
- Aquí: la pluma binaria está; el resto — los mismos tipos con forma binaria.
- Almacenamiento: `.gsbrush`. Medir: las formas de los tamaños pequeños 1–10 px. Aceptación: píxel a
  píxel. Coste: 1–2 D.

### 8. Cosas del pincel
- Presión mínima para el trazo (con un círculo del tamaño mínimo, 2024-08-14), ajuste del corte de
  los ganchos en la pluma de trazo (2018-04-28), « Anti-ondulación » en los pinceles planos grandes
  (2017-11-22), Shift tras el inicio del trazo — en recta según horizontal/vertical (2026-09-15),
  muestra de trazo en el programa mismo (2018-09-17).
- Almacenamiento: ajustes y `.gsbrush`. Aceptación — en cada uno una prueba aparte. Coste: 2–3 D.

### 9. Plantillas de tamaños de lienzo (2018-04-28), memorizar y volver a los ajustes de la
herramienta (2020-01-07)
- Ventana « Nuevo lienzo »: lista de plantillas (añadir, cambiar, borrar, orden); en la herramienta
  — « memorizar » y « volver » (con deshacer del retorno).
- Almacenamiento: ajustes del programa. Coste: 1–2 D.

### 10. Reglas: líneas paralelas, elipses concéntricas, punto de fuga (2017-11-24)
- Añadir tres tipos en `ruler.rs`; edición con tiradores como en las existentes.
- Almacenamiento: en el bloque propio (las reglas de SAI 2026 — capas, no se escriben). Coste: 2 D.

### 11. Grupos y « Gestor de recursos » (2020-01-07), juegos de muestras de color
- Grupos para herramientas, formas, texturas, muestras, bocetos; una ventana para el orden y mover.
- Almacenamiento: ajustes. Coste: 3 D. Menos útil — más tarde.

### 12. Herramientas binarias de la capa de trazo (2020-01-07)
- Pluma, goma, curva, grosor para trazos binarios. En el archivo SAI 2026 están por dentro de
  `liwk` — SAI 2017 probablemente no lea esa capa. Hacer solo si los trazos se guardan aquí aparte y
  `liwk` recibe un compatible. Último punto.

### 13. De 2026 — según las fuerzas
- Varilla y relleno: « Reducir huecos » en las puntas (2026-08-31); modo de operación de selección
  en los ajustes de la herramienta (2026-07-27); estabilizador en el lazo (2026-10-11); conversión
  de la imagen en grises con aviso; lista de tipos en el menú « Ver »; vaciar « Recientes ».

### No hacemos
- Trasvase de los ajustes desde SAI Ver.1, modo tableta « como Ver.1 » (WinTab), reparto sobre los
  núcleos P de Intel — aquí eso no toca el dibujo (tenemos entrada de pluma propia y pool de hilos
  propio).

## Orden de los trabajos

Primero lo que se usa a diario y que no toca los archivos y se comprueba fácilmente. Por eso los
puntos baratos y frecuentes van antes de la dispersión, « Liquify » y las reglas prometidos antes:

1. Paso de control: los trazos base 2026-07-02b contra las hojas 2017 (sin eso no calibrar).
2. Relleno de lazo — tras comprobar que la herramienta está.
3. Desenfoque.
4. Difuminado.
5. Simetría con línea y punto hasta 20 partes.
6. Pincel de dispersión y pluma de efectos.
7. « Liquify » — tras comprobar que la herramienta está y qué modos.
8. Pluma de píxeles y gomas binarias.
9. Cosas del pincel (presión mínima, ganchos, anti-ondulación, Shift tras el inicio, muestra de
   trazo).
10. Plantillas de lienzo; memorizar/volver a los ajustes de la herramienta.
11. Reglas nuevas.
12. Grupos y gestor de recursos.
13. Cosas 2026.
14. Contorno binario — si se encuentra un almacenamiento compatible.

## En cada herramienta de dibujo — comprobar en la entrega

- Historial (un trazo — un paso) y registro de grabación del proceso.
- Simetría, modo sin costuras, estabilizador, reglas.
- Prohibido en las capas 3D, de trazo, de figuras, de texto.
- Traducciones a 9 idiomas; manual ru/en; hoja de ruta ru/en.
- Línea en la autocomprobación (`--self-test`) — para comprobar en Windows.
- Guardar y leer `.gsbrush`, compatibilidad de los archivos de pinceles antiguos.
