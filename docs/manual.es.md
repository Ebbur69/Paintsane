# GrazySAI — Manual de usuario

[English](manual.en.md) | [Русский](manual.md) | [Українська](manual.uk.md) | [Deutsch](manual.de.md) | [Français](manual.fr.md) | **Español** | [Português](manual.pt.md) | [日本語](manual.ja.md) | [中文](manual.zh.md) | [한국어](manual.ko.md)

GrazySAI es un programa de pintura modelado sobre PaintTool SAI 2: pinceles que mezclan pintura con el lienzo, capas, selecciones, reglas y lápices de tableta gráfica. También hace más: animación, deformación de marionetas, capas 3D y paneles que se acoplan como en Clip Studio. Funciona en Windows y Linux (también existen compilaciones para FreeBSD), abre y guarda archivos `.sai2` y lee archivos `.sai` de PaintTool SAI 1.

Si has pintado en SAI, la mayor parte de lo que sabes ya está en su sitio: “como en SAI” en el texto significa exactamente eso. Si no, no hay problema: “Los primeros diez minutos” lleva desde un lienzo vacío hasta una imagen guardada.

**Cómo usar este manual**

- **¿Acabas de instalarlo?** Lee “Instalación y ejecución” y “Los primeros diez minutos”.
- **¿Necesitas hacer algo específico?** Abre “¿Cómo se hace?”: respuestas breves que apuntan a los detalles.
- **¿Quieres los detalles?** Los capítulos siguen el orden de trabajo: ventana → pinceles y color → capas → lienzo y vista → animación y 3D → archivos → personalizarlo.
- **¿Has encontrado una palabra desconocida?** Se explica en el “Glosario” al final.

“Capa → Nueva capa” es una ruta de menú: el menú “Capa”, el elemento “Nueva capa”. Los atajos son los mismos en Windows y Linux; Ctrl es la tecla Ctrl.

**Índice**

- [Instalación y ejecución](#chapter-1)
- [Los primeros diez minutos](#chapter-2)
- [¿Cómo se hace?](#chapter-3)
- [La ventana del programa](#chapter-4)
- [Tableta y lápiz](#chapter-5)
- [Pinceles y herramientas de dibujo](#chapter-6)
- [Color](#chapter-7)
- [Relleno y degradado](#chapter-8)
- [Capas de texto](#chapter-9)
- [Capas](#chapter-10)
- [Selección y desplazamiento](#chapter-11)
- [Lienzo y vista](#chapter-12)
- [Reglas y simetría](#chapter-13)
- [Filtros](#chapter-14)
- [Animación y marioneta](#chapter-15)
- [Capa 3D](#chapter-16)
- [Biblioteca de pinceles](#chapter-17)
- [Taller de pinceles (GrazySAI Studio)](#chapter-18)
- [Complementos](#chapter-19)
- [Archivos y formatos](#chapter-20)
- [Conversor (GrazySAI Convert)](#chapter-21)
- [Personalización](#chapter-22)
- [Glosario](#chapter-23)
- [Diferencias con SAI](#chapter-24)
- [Solución de problemas](#chapter-25)


<a id="chapter-1"></a>

## Instalación y ejecución

Las compilaciones listas para usar están en la página [Releases](https://github.com/grazyping/GrazySAI/releases).

- **Windows**: descarga `GrazySAI-…-windows-x86_64.zip`, descomprímela y ejecuta `GrazySAI.exe`. No es necesaria instalación.
- **Linux**: descarga `GrazySAI-…-linux-x86_64.tar.gz`, descomprímela y ejecuta `./GrazySAI` (puedes pasar un archivo: `./GrazySAI drawing.sai2`).

Windows 7, 8 y FreeBSD tienen sus propias compilaciones en la misma página.

Un archivo también puede abrirse arrastrándolo sobre la ventana.

### Actualizaciones

Al iniciar, el programa comprueba GitHub en busca de una versión más reciente. Si existe, aparece “⬆ Version … is out” a la derecha de la barra de menú. Hágale clic para ver los cambios y presione “Descargar e instalar”: el programa descarga el archivo, lo verifica e instala la nueva versión reemplazando a la anterior. La nueva versión se ejecuta tras un reinicio (“Reiniciar ahora” — una vez guardado el lienzo). Si la actualización falla (sin conexión, sin acceso de escritura al folder del programa), la ventana ofrece la página de lanzamiento para que la descargue manualmente.

La comprobación al iniciar se puede desactivar: “Ayuda → Buscar actualizaciones al iniciar”. Para comprobar manualmente: “Ayuda → Buscar actualizaciones…”. La página del proyecto es “GitHub” a la derecha de la barra de menú o “Ayuda → GrazySAI en GitHub”. En Windows se requiere Windows 10 (1803) o posterior.

### Idioma

La interfaz está traducida a 10 idiomas: English, Русский, Українська, Deutsch, Français, Español, Português (Brasil), 日本語, 简体中文, 한국어. En el primer inicio GrazySAI usa el idioma del sistema (English si no está en la lista). Para cambiarlo: “Ventana → Idioma (Language)” — cambia al instante, sin reinicio, y la elección se recuerda. Japonés, chino y coreano requieren una fuente del sistema con caracteres CJK (siempre presente en Windows; el paquete Noto CJK en Linux).

<a id="chapter-2"></a>

## Los primeros diez minutos

Una breve lección: desde un lienzo vacío hasta un archivo guardado. Todo se puede deshacer — **Ctrl+Z** deshace un paso, **Ctrl+Y** lo vuelve a traer.

1. **Crea un lienzo.** “Archivo → Nuevo lienzo” (Ctrl+N): elige un tamaño predefinido, por ejemplo 1200×900, y pulsa OK. El lienzo se abre en una pestaña debajo del área de trabajo. En el primer lanzamiento ya hay un lienzo vacío.
2. **Elige un pincel.** En la cuadrícula de pinceles, en la columna de herramientas junto al lienzo, haga clic en **Lápiz** para líneas o **Pincel** para trazos suaves y mezcla de pintura. Las teclas `[` y `]` o el control deslizante “tamaño” debajo de la cuadrícula cambian el tamaño; “Dureza” va desde un borde suave hasta uno nítido.
3. **Elige un color.** El anillo de la rueda de color es el matiz, el cuadrado interior es la saturación (derecha) y el brillo (arriba). Un color ya presente en la imagen se toma con **Alt + clic**.
4. **Pintar.** La presión del lápiz cambia el grosor y la densidad. También funciona el ratón: la presión es entonces constante y su valor se muestra en la barra de estado. Para una línea más suave, aumenta el valor de “Estabilizador” en la barra superior (3 por defecto): la línea se retrasa un poco respecto al lápiz pero queda suave.
5. **Corregir un error.** Ctrl+Z; la **Borrador** es la tecla E. Si hay muchos errores, abre “Ventana → Historial” y haz clic en el paso al que quieres volver.
6. **Pintar en capas separadas.** El botón “Nueva capa” está debajo de la lista de capas a la izquierda. Una imagen en su propia capa puede ocultarse con el ojo, hacerse semitransparente (“opacidad”) y reordenarse arrastrando la capa en la lista. El candado “Conservar opacidad” permite recolorar lo pintado sin alterar sus bordes.
7. **Rellenar un área.** La herramienta **Relleno** (en la columna de herramientas sobre la cuadrícula de pinceles): haz clic en un área cerrada. Si el color se filtra por huecos del contorno, activa “Cerrar huecos” en los ajustes de la herramienta.
8. **Mover la vista.** Rueda del ratón — zoom en el cursor; Espacio + arrastrar (o el botón central) — desplazamiento; Shift+PageUp y Shift+PageDown — rotar 15°; H — invertir. Solo cambia la visualización, no la imagen. Una vista invertida es una forma rápida de detectar trazos torcidos.
9. **Guardar.** Ctrl+S escribe un archivo `.sai2` con todas las capas (SAI 2 lo abre también). Para mostrar o enviar la imagen usa “Archivo → Exportar…” (PNG, JPEG, …); para Photoshop usa “Guardar como” y elige PSD.
10. **Qué sigue.** “¿Cómo se hace?” tiene respuestas listas; “Capas” cubre máscaras, recortes y efectos; “Animación y marioneta” y “Capa 3D” son lo que SAI no tiene.

<a id="chapter-3"></a>

## ¿Cómo se hace?

Respuestas breves a preguntas frecuentes. Los detalles están en los capítulos indicados entre corchetes.

### Dibujo

- **Necesito una línea recta.** Aumenta el valor de “Estabilizador” en la barra superior. El botón “Línea recta” junto a él dibuja una línea recta desde el punto donde presionas, y Shift presionado durante el trazo la mantiene estrictamente horizontal o vertical. Para líneas tipo regla usa “Regla → Mostrar regla” (Ctrl+R). (“Pinceles y herramientas de dibujo”, “Reglas y simetría”)
- **Quiero pinturas que se mezclen como las reales.** Usa Pincel, Agua o Marcador y aumenta “Mezcla” y “Persistencia” en la configuración del pincel. (“Pinceles y herramientas de dibujo”)
- **Necesito un color de una imagen.** Alt + clic toma un color del lienzo. Coloca la muestra junto a él: “Ventana → Imagen de referencia…”, o suelta la imagen en la ventana manteniendo Ctrl. (“Lienzo y vista”)
- **Pinta de forma simétrica.** “Regla → Simetría”: espejo horizontal, vertical, en ambos ejes o “Radial”. (“Reglas y simetría”)
- **Pinta una textura sin costuras.** “Ver → Modo envolvente (el lienzo se repite)”: el lienzo se repite como baldosas y un trazo que sale del borde vuelve por el otro lado. (“Lienzo y vista”)
- **Rellena áreas bajo el dibujo de línea.** El Cubo con “Cerrar huecos”. O coloca manchas de color en las áreas en una capa nueva y elige “Capa → Colorear por líneas”. Si el dibujo de línea está en una capa separada, márcalo como “Origen de selección”. (“Relleno”, “Capas”)

### Capas y selecciones

- **Prueba colores sin arruinar la imagen.** Pinta en una capa separada o coloca “Capa → Nueva capa de corrección” encima. (“Capas”)
- **Pinta dentro de las líneas.** Activa “Máscara de recorte” para la capa (solo muestra dentro de la capa inferior) o el candado “Conservar opacidad”. (“Capas”)
- **Oculta parte de una capa sin borrar.** El botón “Nueva máscara de capa” debajo de la lista de capas: negro en la máscara oculta, blanco lo devuelve. (“Capas”)
- **Mueve, rota o estira una pieza.** Selecciónala (M — rectángulo, L — lazo, W — varita), luego Ctrl+T; Enter aplica, Esc cancela. Para solo moverla, Ctrl + arrastrar. (“Selección y desplazamiento”)
- **Mueve una capa arriba o abajo.** Arrástrala en la lista de capas o presiona Ctrl+`[` y Ctrl+`]`. (“Capas”)

### Archivos

- **Abre una imagen de SAI.** Suelta el archivo `.sai2` en la ventana o usa “Archivo → Abrir” (Ctrl+O). Capas, modos, máscaras y curvas se mantienen. (“Archivos y formatos”)
- **Entrega una imagen a Photoshop o Krita.** “Archivo → Guardar como” y elige PSD (para Krita y GIMP OpenRaster también funciona): capas, carpetas y modos se transfieren. (“Archivos y formatos”)
- **Enviar una imagen.** “Archivo → Exportar…” → PNG, JPEG, WebP y otros (aplanados). Un sello de agua — “Archivo → Marca de agua…”. (“Archivos y formatos”)
- **Convertir muchos archivos a la vez.** El programa GrazySAI Convert. (“Convertidor”)
- **Recuperar el trabajo tras un fallo.** Iniciar el programa de nuevo: ofrece restaurar la última copia (se escribe una copia cada 3 minutos si hubo ediciones). (“Configuración y recuperación”)
- **Mostrar a un cliente que lo pinté.** “Archivo → Grabación del proceso → Iniciar grabación”, luego “Exportar vídeo…”. (“Archivos y formatos”)

### Otras posibilidades

- **Añadir pinceles de Clip Studio, Krita, Photoshop, GIMP.** Arrastrar los archivos de pincel sobre la ventana — van a la “Biblioteca de pinceles”. (“Biblioteca de pinceles”)
- **Crear mi propio pincel.** Cambiar los ajustes del pincel en la cuadrícula; para guardarlo como archivo, botón derecho sobre el pincel → “Guardar pincel…”. Para trabajo fino y pruebas existe el taller de pinceles. (“Pinceles y herramientas de dibujo”, “Taller de pinceles”)
- **Crear una animación GIF.** “Animación → Nueva carpeta de animación”, dibujar los fotogramas (cels), luego “Animación → Exportar animación”. (“Animación y marioneta”)
- **Animar una imagen sin redibujar.** “Capa → Marioneta (Puppet)…”: colocar clavijas y arrastrar. (“Animación y marioneta”)
- **Pintar sobre la pose de una figura.** “Capa → Nueva capa 3D…”: cargar el modelo, ajustar la pose, pintar sobre él o convertirlo en líneas. (“Capa 3D”)
- **Organizar los paneles como en Clip Studio.** “Ventana → Paneles acoplables”. (“La ventana del programa”)
- **Asignar una tecla o crear mis propios botones.** “Ventana → Atajos de teclado…” y “Ventana → Acceso rápido”; Ctrl+Shift+P busca cualquier comando por nombre. (“Personalización”)
- **Repetir un conjunto de acciones.** “Ventana → Acciones automáticas…”: grabar una vez, reproducir con un botón. (“Personalización”)

<a id="chapter-4"></a>

## La ventana del programa

La ventana tiene cinco partes:

- **El menú y la barra rápida** en la parte superior. Debajo del menú hay botones para deshacer, selección, zoom, rotación de vista y volteo, “Estabilizador” y la regla.
- **La columna izquierda**: el explorador (todo el lienzo como una copia pequeña), propiedades de capa (modo de fusión, opacidad, bloqueos, “Máscara de recorte”, “Origen de selección”), botones de capa y la lista de capas con miniaturas.
- **La columna de herramientas** junto al lienzo: la rueda de color, las pestañas de grupos de herramientas, las herramientas comunes (selección, lazo, varita, relleno, mover, zoom, mano, selector de color), los colores principal y de fondo, la cuadrícula de pinceles, una vista previa del trazo y la configuración del pincel actual.
- **El lienzo** en el centro, con las pestañas de las imágenes abiertas debajo.
- **La barra de estado** en la parte inferior: mensajes, origen de la presión (pluma o ratón), “Disco usado” (el disco que almacena el historial de deshacer) y “Memoria usada”.

Los paneles pueden reorganizarse: **Tab** oculta todos los paneles y deja solo el lienzo, “Ventana → mostrar” activa cada uno por separado, cualquiera de las columnas puede moverse a la derecha (“Paneles de navegador y capas a la derecha”, “Paneles de color y herramientas a la derecha”), y “Paneles acoplables” (abajo) permite organizarlos como se desee.

### Navegador

El **explorador**, como en SAI: el lienzo completo como una copia pequeña, un marco oscuro para lo que muestra la ventana, con una línea desde su centro hasta la parte superior de la vista (gira con la vista). Arrastrar desde cualquier punto mueve la vista por la misma cantidad; un clic no salta la vista.

### Herramientas habituales

Las herramientas comunes — selección, lazo, varita, relleno, mover, zoom, mano, selector de color — se sitúan por encima de la cuadrícula de pinceles. Cada una tiene sus propios botones en el panel. La selección tiene el modo (sustituir, añadir, restar, intersectar; Shift y Alt siguen funcionando), “Todos”, “Deseleccionar”, “Invertir”; Mover tiene volteo de capa y rotación; Zoom, Mano y Rotate tienen zoom, “Ajustar a la ventana”, rotación, volteo y restablecimiento de la posición.

### Paneles flotantes y acoplables

“Ventana → Paneles separados” (como en SAI): herramientas, color, capas o explorador — cada panel en su propia ventana que puede ir a otro monitor; cerrar esa ventana devuelve el panel.

“Ventana → Paneles acoplables” ofrece una disposición estilo Clip Studio: el explorador, las capas, el color, las herramientas, la línea de tiempo y el propio lienzo se convierten en pestañas. Arrastre una pestaña y el destino donde aterrizará se iluminará: un borde de otro panel, una pestaña adyacente o una ventana flotante sobre el lienzo (suelte fuera de los marcadores). La cruz en una pestaña oculta el panel, como “Ventana → mostrar”. La disposición y las posiciones de las ventanas flotantes se recuerdan y se guardan en los espacios de trabajo; “Restablecer disposición de paneles” recupera las columnas de SAI. Con la opción desactivada, los paneles permanecen en dos columnas como en SAI.

### Historial y tema oscuro

“Ventana → Historial” lista los pasos: haga clic en un paso para devolver la imagen al estado posterior a él (los pasos deshechos aparecen desvanecidos y también se pueden hacer clic); “Estado inicial” regresa al inicio.

El menú “Ventana” tiene “Tema oscuro”: paneles y menús oscuros; el lienzo, el papel y los colores del dibujo permanecen inalterados.

### Otros comandos de los menús Ventana y Vista

Las teclas de acceso rápido en los elementos del menú y los menús emergentes pueden ocultarse: “Ventana → Mostrar atajos de teclado”.

El menú “Ventana”, como en SAI: escala de la interfaz (100–200%), el panel de color y herramientas y el explorador y panel de capas a la derecha o izquierda, pantalla completa (F11, Shift+Tab), “Mostrar todos los paneles” (Tab deja solo el lienzo), “mostrar” para cada panel por separado (explorador, capas, color, herramientas, barra rápida, pestañas de vista, barra de estado), puntero de punto para pinceles, círculo de tamaño de pincel. El panel de color tiene un **papel de boceto** (último botón): pinte en él con el pincel actual (con presión de lápiz, en píxeles de pantalla) para mezclar un color; Alt + clic o clic derecho selecciona un color, “×” lo borra. El menú “Ver”: rotar y espejar la vista, “Restablecer posición de la vista” (Home), “Restablecer ángulo de la vista” (Shift+Home), 100% (Ctrl+Alt+0). Porcentajes de zoom, como en SAI, en píxeles de pantalla: con escalado de Windows al 125–150%, el 100% muestra un píxel de imagen por píxel de pantalla, sin desenfoque.

<a id="chapter-5"></a>

## Tableta y lápiz

- **Windows**: el lápiz funciona a través de Windows Ink (actívelo en el controlador; para XPPen — “Windows Ink”). WinTab puede activarse para presión, inclinación y rotación: “Configuración → Windows: lápiz vía WinTab” (una nueva opción, no marcada con una tableta real; si no hay presión, desactívela).
- **Linux**: la presión, la inclinación y la rotación se leen directamente (XInput 2), sin necesidad de configuración.
- La inclinación y la rotación del lápiz son entradas de dinámica del pincel (“Inclinación del lápiz”, “Dirección de inclinación”, “Giro del lápiz”). Marcas, controladores y modelos verificados — `docs/42-tablets.es.md`.
- La parte trasera del lápiz es un borrador.
- Los botones del lápiz son los botones central y derecho del ratón: “Opciones → Botón inferior del lápiz / Botón superior del lápiz” — mano, selector, paleta en el cursor, deshacer o nada. Las teclas rápidas de la tableta se convierten en teclas de teclado por el controlador — asigna los atajos de GrazySAI a ellas en el controlador.
- La barra de estado inferior muestra de dónde proviene actualmente la presión (“lápiz” o “ratón”) y su valor.

<a id="chapter-6"></a>

## Pinceles y herramientas de dibujo

Todos los pinceles están en la **cuadrícula** de la columna de herramientas. Selecciona una celda: aparecen debajo las configuraciones de ese pincel y, encima, una vista previa del trazo que cambia con ellas. A continuación se explica cada configuración, luego los pinceles especiales (esparcir, pincel de píxeles, estorbar, desenfoque).

En la cuadrícula: **Lápiz**, **Aerógrafo**, **Pincel**, **Acuarela**, **Rotulador**, **Borrador**, **Pluma de selección** (pincel de selección), **Borrador de selección** (borrador de selección), **Degradado**. Los valores predeterminados coinciden con una nueva herramienta en SAI.

Como en SAI, la cuadrícula puede modificarse: haz clic derecho en una celda vacía para añadir una nueva herramienta del tipo que necesites (incluido el **Pluma binaria** — líneas sin suavizado de bordes — y el **Relleno**); haz clic derecho en una herramienta para “Duplicar”, “Eliminar…”, “Propiedades…” (su propio nombre y una segunda línea debajo) y “Al grupo”. La lista de nuevas herramientas muestra iconos. La cuadrícula se mantiene entre ejecuciones.

Los **grupos de herramientas** son pestañas encima de las herramientas comunes, como en SAI 2: “Básicas” y “Binarias” (pinceles binarios y de arte de píxeles, borradores binarios, cubo). Haz clic derecho en una pestaña para “Nuevo grupo”, “Renombrar…”, “Eliminar grupo” (sus herramientas pasan al primer grupo). Seleccionar una herramienta por su tecla abre su grupo.

| Ajuste | Función |
|---|---|
| Dureza | Cinco pasos de borde, desde el más suave hasta el más duro |
| Tamaño | Diámetro en píxeles; `[` y `]` — tamaño anterior o siguiente de la cuadrícula de tamaños. La lista a la izquierda de la barra es el rango de la barra, como en SAI: ×0.1 (0.1–10), ×1 (1–100), ×5 (5–500), ×10 (10–1000), ×50 (50–5000) |
| Mínimo | Tamaño a la presión más ligera; el icono de lápiz en la fila activa la presión sobre el tamaño |
| Densidad, Densidad mínima | Opacidad del trazo y su valor a presión ligera; el icono de lápiz — presión sobre la densidad |
| “Presión sobre la mezcla” | Pinceles de mezcla: la presión cambia la mezcla |
| Forma, Textura | La lista y la intensidad siempre se muestran; el triángulo a la izquierda abre el resto |
| Mezcla, Dilución, Persistencia | Solo Pincel, Agua y Marcador (véase abajo) |
| Configuraciones avanzadas: Nitidez, Amplificar dens., “Presión sobre la densidad como en la versión 1” | Ajuste fino de borde y densidad, como en SAI; los iconos a la derecha del encabezado son “Restaurar ajustes reservados” y “Reservar ajustes actuales” |

La cuadrícula de tamaños puede mostrar solo números y situarse encima de las configuraciones del pincel: “Ventana → Lista de tamaños solo con números” y “Lista de tamaños encima de los ajustes”. El fondo del menú Vista lista los lienzos abiertos con su zoom, como en SAI.

**Estabilizador** (barra rápida): 0–100 y S-1…S-7 — cuanto más alto, más suave es la línea y más se retrasa respecto al lápiz. (La referencia SAI limitaba los niveles planos a 15; el rango se extendió a 100 tras feedback de usuarios — mismo algoritmo.)

**Línea recta** (botón de barra rápida, como en SAI): cada trazo es una línea recta desde donde comienza. Shift + pulsación dibuja una línea desde el final del último trazo.

**Mezcla con el lienzo** (Pincel, Agua, Marcador):

- “Mezcla” — cuánto del color del lienzo se mezcla en la pintura;
- “Dilución” — cuánto de la transparencia del lienzo recoge la pintura;
- “Persistencia” — cuánto tiempo la pintura se mantiene arrastrada;
- “Umbral desenf.” — por debajo de esta presión el pincel solo difumina.

El agua también difumina la capa debajo del trazo.

**Dinámica** (la sección “Dinámica”): los enlaces “entrada → curva → parámetro” sobre la presión de SAI. Entradas: presión, velocidad, dirección del trazo, distancia desde el inicio del trazo, aleatorio (velocidad y distancia tienen una “Escala” — cuántos píxeles cuentan como el rango completo). Parámetros: tamaño, densidad (multiplicadores), rotación de la punta y grosor, dispersión a lo largo del trazo. La curva tiene 4 puntos: los extremos se mueven arriba y abajo, los medios en cualquier lugar; la curva también puede descender. Ejemplos: “Distancia → tamaño” con una curva descendente atenúa el trazo; “Aleatorio → Dispersión” da salpicaduras; “Velocidad → Densidad” descendente hace que los trazos rápidos sean más ligeros. Varios enlaces a un mismo parámetro se multiplican (rotación y dispersión se suman). “Del complemento” — dinámica personalizada de un complemento instalado (una función por pincelada, docs/36-plugins.es.md). La dinámica se guarda en el archivo del pincel.

**Forma y textura** (las secciones “Forma” y “textura”, como en SAI 2):

- “Forma” — un círculo simple o una mancha del folder `blotmap`: el borde del trazo se vuelve irregular siguiendo el patrón. “Intensidad” establece cuánto, “Zoom” el tamaño del patrón (10–500 %). La dureza del pincel cambia qué tan nítida es la mancha. Después de las manchas, la lista tiene las cerdas del folder `bristle`: cada pelo dibuja su propia línea a lo largo del trazo; “Tamaño del pelo”, “Pelo mín.”, “Aleatorio”, “Dirección” (Ninguna, Automático, Dirección del lápiz).
- “textura” — un patrón del folder `brushtex` o el papel de la capa actual: en un patrón las partes oscuras retienen la pintura, en el papel de capa las claras lo hacen (como en SAI). “Intensidad”, “Zoom”, “Según densidad mín.” (el patrón es más débil en pinceles finos y a presión ligera).
- “Punta” (en la sección “Forma”) — un círculo o una imagen: cada pincelada se dibuja con esa imagen (su lado más largo es el tamaño del pincel), “Girar” establece su ángulo. “Añadir imagen…” en la lista, arrastrar una imagen sobre la ventana con Shift, o abrir un pincel de GIMP `.gbr` convierte una imagen en la punta de la herramienta actual: oscuro sobre blanco u opaco sobre transparente es pintura. Las puntas se guardan en la carpeta de configuración bajo `tips`. El espaciado por defecto de las pinceladas es del 10 % del tamaño. Con una punta, el cursor del pincel es el marco de la imagen con su rotación.
- “grosor de la punta” aplasta la punta a lo largo de su segundo eje (un pincel redondo se convierte en una elipse), “Girar” establece el ángulo, “a lo largo del trazo” gira la punta con la dirección del trazo: eso crea un pincel de caligrafía (por ejemplo, grosor 20 %, rotación 45°).
- Un conjunto de imágenes (pinceles `.gih` de GIMP, conjuntos dentro de pinceles de Krita y CSP) — las pinceladas cambian a lo largo del trazo: en orden o “aleatorio” (la fila “Conjunto” en la sección “Forma”).
- Pinceles de Photoshop `.abr` (“Archivo → Abrir”, arrastrar y soltar o “Añadir imagen…”): cada pincel del archivo se convierte en una punta separada en la lista “Punta”, la primera va al pincel actual. Solo se toman las imágenes de los pinceles; las configuraciones de Photoshop (espaciado, dispersión, etc.) no se transfieren.
- Los patrones están fijados al lienzo, no al trazo. Los archivos de patrones provienen de SAI: si las listas están vacías, introduce la carpeta de SAI (con `blotmap` y `brushtex`) directamente en la sección; la carpeta de papel también funciona.

### Dispersión y pluma de efectos

La herramienta de cuadrícula “Dispersión” (Scatter de SAI 2 2018+): cada paso de trazo coloca una o varias formas (la punta de “Forma → Punta” o un círculo). La sección “Dispersión”: “Ángulo según” (none, auto, pen direction), ángulo y su jitter, escalado de forma y jitter de tamaño, “Separación” — desplazamiento a través del trazo hasta dos tamaños de pincel (“Todas las direcciones” añade desplazamiento a lo largo de él, “Gaussiano” mantiene las formas más cerca de la línea), “An:Al” y su jitter, “Cantidad” por paso y su jitter, “Tamaño absoluto”, “Posición entera”. Color: “Principal → fondo”, tono, saturación y jitter de brillo — para todo el trazo o “A cada forma”. Las distribuciones se contrastan contra SAI 2026 en vivo.

El “Pluma de efectos” es un lápiz simple cuyo trazo continúa con el modo de fusión elegido en la lista “Modo” (multiply, screen, overlay, shade, shine y otros): sobre pintura según la fórmula del modo, sobre píxeles transparentes como pintura normal. La lista “Modo” funciona también para Scatter.

### Pluma de pixel art y herramientas binarias

El “Pluma de pixel art” (pestaña Binary en SAI 2) pinta puntos sin anti-aliasing y sin presión: el tamaño se redondea a un entero y un punto es un círculo de píxeles exactamente como en SAI (verificado en tamaños 1–20). También hay un borrador binario, un lápiz de selección binario y borrador. “cuentagotas → Color de la capa (ARGB)” (Pixel Art Pen): Alt-click toma el color y la opacidad del píxel de la capa actual; un píxel transparente hace que el lápiz borre.

Grupos SAI 2 listos: clic derecho en una pestaña de grupo de herramientas → “Grupo como en SAI 2” → “Ver.1” (herramientas estilo SAI 1: lápiz, pincel, agua, “Lienzo”, “Paper”, “Crayon”, etc.) o “Artístico” (lápiz, agua, óleo, gouache, tiza). Las formas y texturas provienen de la carpeta SAI 2 si está configurada; sin ella las herramientas pintan sin ellas.

### Difuminar

La herramienta de cuadrícula “Difuminar” (de SAI 2 2017-11+): arrastra la pintura del lienzo junto con el pincel, como un dedo; no deposita pintura propia. La fuerza sigue la densidad y la presión. “Coloreado” (off por defecto) mezcla el color del pincel; debajo de “Presión sin color” el pincel solo arrastra. Comportamiento ajustado al SAI 2026 en vivo (nuestro propio modelo, no el código de SAI).

### Desenfoque

La herramienta de cuadrícula “Desenfoque” (desde SAI 2 2020+; clic derecho en una celda vacía): un pincel que solo desenfoca lo que hay debajo y no deposita pintura. “Ancho de desenfoque” establece hasta qué distancia actúa; la densidad sigue la presión (presión ligera — un desenfoque suave). Verificado contra la versión oficial en vivo de SAI 2 2026.

### Ajustes del pincel

- Por encima de los ajustes del pincel — un trazo de previsualización de este pincel; sigue los ajustes.
- “Avanzado → Antiganchos” corta los giros en los extremos del trazo que sean más cortos que la longitud dada (en píxeles de pantalla) cuando el lápiz se levanta; mientras el lápiz se mueve, el extremo del trazo se retrasa esa longitud.
- Mantener Shift presionado durante un trazo lo mantiene recto — horizontal o vertical (según el primer movimiento); soltar Shift y el trazo vuelve a ser libre.
- “Opciones… → Presión mínima para el trazo” — una presión más ligera no pinta (evita toques accidentales), y la presión del pincel se cuenta desde el umbral; el cursor muestra el círculo de menor tamaño.
- Clic derecho en una celda de herramienta: “Reservar ajustes actuales”, “Restaurar ajustes reservados”, “Deshacer restauración”.

<a id="chapter-7"></a>

## Color

Los colores principales pintan; el color de fondo está junto a él (intercámbialos con la flecha o la tecla X). Un color puede elegirse en la rueda, con los deslizador, con el mezclador, de las muestras o con el selector.

- Rueda de color: el anillo es el matiz, el cuadrado es la saturación (a la derecha) y el valor (arriba).
- Los botones por encima de la rueda muestran y ocultan las vistas del panel de color: la rueda, los deslizador RGB (rojo, verde, azul, 0–255), los deslizador HSV (matiz 0–359, saturación y valor 0–100; “Ventana → Modo HSV/HSL”: V-HSV como predeterminado de SAI, HSL o HSV). Varios pueden mostrarse a la vez; la elección se recuerda.
- Mezclador de color (cuarto botón): cuatro barras. Hacer clic en un extremo de una barra coloca el color actual allí; hacer clic o arrastrar en el centro toma el color mezclado — un marcador muestra dónde.
- Muestras (quinto botón): hacer clic en una celda para tomar su color; clic derecho — “Registrar color” (guardar el actual) o “Eliminar color”. Dos filas son visibles, deslizar para ver el resto. El mezclador y las muestras se mantienen entre ejecuciones.
- El color con el que pinta se introduce en la primera celda de muestra vacía por sí mismo (las celdas llenas permanecen). Una paleta GIMP (`.gpl`) o Krita (`.kpl`) puede abrirse con “Archivo → Abrir” o arrastrarse sobre la ventana — sus colores llenan las muestras en orden (sustituyendo a las anteriores).
- La flecha junto a los cuadrados de color principal y de fondo (o la tecla X) los intercambia.
- Selector de color: Alt + clic (o la herramienta Selector de color; su panel tiene “Solo la capa actual”).

<a id="chapter-8"></a>

## Relleno y degradado

Tres formas de rellenar: el cubo (una zona de un solo color), el relleno con lazo (un lugar delimitado) y el degradado (una transición suave).

### Relleno

- El **cubo** rellena una zona conectada de color similar con el color principal. La tolerancia funciona como en la varita mágica.
- **Cerrar huecos** (cubo y varita): el relleno no se filtra a través de las rupturas del dibujo hasta el doble de ese ancho; **Bajo la línea** — el relleno se extiende ese número de píxeles bajo el borde de la línea para que no quede un borde brillante. En lienzos muy grandes, rellenar con estas opciones es más lento.
- **Reducir pequeñas omisiones** (junto con “Cerrar huecos”, como en SAI 2026): el relleno llega hasta las puntas más finas de las líneas que se estrechan y las colas de trazo tenues, donde permanecen píxeles sin rellenar de otro modo.
- **Alt+Supr** rellena la selección (sin selección — toda la capa).

### Degradado

La celda “Degradado” en la cuadrícula de pinceles (como en SAI). Arrastrar sobre el lienzo — el color cambia uniformemente desde el inicio hasta el final; los extremos pueden moverse y los ajustes modificarse hasta pulsar “Aplicar” (Intro); Esc cancela.

- “Forma”: “Lineal” o “círculo” (desde el inicio hacia afuera).
- “Color”: “Principal → fondo” o “Principal → transparencia”.
- “Invertir” intercambia los extremos, “Curva en S” lo hace más suave cerca de los extremos.
- Con una selección, el degradado se aplica solo dentro de ella; el bloqueo de transparencia mantiene la opacidad.

### Relleno con lazo

La herramienta de cuadrícula “Relleno con lazo” (clic derecho en una celda vacía; en SAI 2 desde 2026): delinear una zona y se rellena con el color principal. Delinear de forma libre, poligonal (clics; doble clic o Intro finaliza, Esc cancela) o ambas (libre mientras se mantiene pulsado el botón).

“Solo zonas cerradas” rellena no todo el contorno, sino lo que las líneas encierran en su interior (útil para rellenar varios puntos en un solo movimiento): “transparente”, “transparente (difuso)”, “color similar” (el color donde comienza el contorno), “no transparente” y sus tolerancias. **“Tolerancia de huecos”** cierra los espacios en las líneas: un anillo con un hueco se rellena cuando la tolerancia supera la mitad del hueco. “Dilatar” expande el relleno en ese número de píxeles; “Ignorar partes pintadas” rellena solo los píxeles vacíos; “Buscar en” — la capa actual, las capas marcadas como “Origen de selección” o la imagen combinada. El relleno permanece dentro de la selección a menos que esté activada “Ignorar selección”.

<a id="chapter-9"></a>

## Capas de texto

Las capas de texto de `.sai2` se muestran con la fuente elegida en SAI (si está instalada) y se guardan tal como estaban. La herramienta Texto (botón “T”) funciona como en SAI: un clic en el lienzo crea una capa de texto de inmediato y escribes directamente en el lienzo (Enter para una nueva línea, flechas, Inicio/Fin, Retroceso/Supr. Pulsa Esc o cambia de herramienta para terminar; haz clic en el texto seleccionado para editarlo). Los ajustes están en el panel de la herramienta: Vertical, color (el color principal), tamaño, Negrita, Cursiva y una lista de fuentes con búsqueda; modifican el texto al instante. Toda la edición es un solo paso de deshacer. Los pinceles no pintan sobre el texto — rasterízalo primero (“Capa → Rasterizar capa”). Las reglas de perspectiva de versiones más recientes de SAI no se muestran, pero también se guardan.

<a id="chapter-10"></a>

## Capas

Una capa es una hoja transparente sobre la que pintar. Una imagen suele construirse con varias capas: líneas, color, sombras, fondo. De ese modo cualquier parte puede ocultarse, moverse, recolorarse o corregirse sin tocar el resto. Las capas se apilan en la lista de la izquierda; las superiores yacen sobre las inferiores, y las capas pueden agruparse en carpetas.

- Botones y el menú “Capa”: nueva capa, nueva carpeta, nueva capa de líneas, nueva capa de formas, copiar, eliminar, borrar (Delete), transferir hacia abajo (F), fusionar hacia abajo (Ctrl+E), ordenar, voltear, rotar capa 90° (alrededor del centro de su pintura), “contorno”, “Luminancia a opacidad”, “Rasterizar capa”, “Combinar capas visibles” (capas visibles en una nueva capa, las ocultas permanecen), “Acoplar imagen”, “Propiedades de la capa” (nombre; también un doble clic en la capa).
- **“contorno”** — como en SAI: traza el contorno del dibujo de la capa con el color principal, 1–25 px hacia adentro, centrado o hacia afuera; “Aplicar también a los bordes del lienzo” también traza donde el dibujo se encuentra con el borde del lienzo.
- **Orden**: arrastra una capa en la lista con el ratón o el lápiz. La capa arrastrada se desvanece en su sitio y una etiqueta sigue al cursor. Una barra azul con marcas de extremo muestra dónde irá (la parte superior de una fila — por encima de esa capa, la inferior — por debajo de ella, por encima o por debajo de toda la lista — al principio o al final); pasar el cursor por el centro de una carpeta la traza — la capa va dentro y la carpeta se abre. Un cursor “no permitido” significa que no se puede soltar allí (mismo sitio, o una carpeta dentro de sí misma). La lista se desplaza en sus bordes, Esc cancela el arrastre, Ctrl+Z deshace un movimiento finalizado.
- **Propiedades**: modo de fusión (los 28 modos de SAI), opacidad, visibilidad (el ojo en la lista), “Máscara de recorte” (visible solo dentro de la capa inferior), carpeta “Pasar a través”.
- **Bloqueos**: “Conservar opacidad” (el pincel cambia solo el color), proteger del dibujo, proteger del movimiento, proteger de la modificación.
- **“Origen de selección”**: la varita mágica y el cubo leen el color de todas las capas marcadas juntas. Útil para rellenar color bajo el dibujo lineal mantenido en una capa separada.
- **Ctrl + click en una miniatura** — seleccionar por la opacidad de la capa. Con Shift — añadir, con Alt — restar.

### Papel (textura de la capa)

En las propiedades de la capa, la sección “textura”: elegir una textura, escala (10–500 %) y fuerza (0–100). La pintura de la capa se vuelve irregular, como en papel; funciona también para carpetas.

Las texturas se toman de la carpeta `papertex` de SAI (GrazySAI no las incluye). Si la lista está vacía, escribe la ruta a esa carpeta en el campo por encima de la lista y pulsa OK; la ruta se recuerda. Los archivos `.sai2` con papel se abren y guardan con él.

### Colorear a partir de los contornos

En una nueva capa, coloque manchas de color en las áreas a rellenar (una mancha — una área, colores diferentes — áreas diferentes) y seleccione “Capa → Colorear por líneas”. Los colores se extienden hasta las líneas de todas las capas visibles; los pequeños huecos en el contorno (hasta ~6 px) impiden que el color pase cuando ambos lados tienen sus propias manchas. El resultado es una nueva capa “colorear” en modo Multiplicar debajo de la capa de manchas, como píxeles planos que puede retocar con un pincel. La capa de manchas permanece — ocúltele si lo desea.

### Máscaras de capa

- **Crear**: el botón “Nueva máscara de capa” debajo de la lista de capas o “Capa → Nueva máscara de capa”. Aparece una miniatura de máscara a la derecha de la miniatura de la capa, y el pincel pinta en la máscara al instante.
- **Pintar en la máscara**: haga clic en la miniatura de la máscara (se delinea). Negro oculta la capa, blanco la muestra, gris la muestra parcialmente; el borrador muestra. Haga clic en la miniatura de la capa para pintar en la capa nuevamente.
- “Capa → Aplicar máscara” borra la parte oculta de la capa y elimina la máscara; “Eliminar máscara” quita la máscara sin cambiar la capa.
- La máscara se mueve, transforma y voltea junto con su capa. Fusionar hacia abajo funciona también con capas enmascaradas: la máscara de la capa inferior se aplica a ella.
- Las máscaras de archivos SAI se abren y guardan.

### Efectos de capa

Propiedades de capa, sección “Efectos de capa”:
- **Ribete** — el trazo se engrosa a lo largo del borde, como acuarela; ancho 1–15, intensidad 0–100;
- **Bicolor** — cada canal de color es o bien completo o bien vacío; umbral 0–100.

Solo capas normales (no carpetas).

### Estilos de capa

“Capa → Estilo y corrección de capa…” (similar al “Propiedades de la capa” de Clip Studio y los “Estilos de capa” de Photoshop): un **borde exterior** (ancho 1–64, color, opacidad), una **sombra** (desplazamiento, desenfoque), un resplandor **exterior** y una **superposición de color**. Los píxeles de la capa no cambian — el estilo se calcula para la visualización y al aplanar; una capa estilizada muestra “fx” en la lista. Solo capas normales (no carpetas, líneas o capas 3D). SAI y PSD no conocen estos estilos: antes de entregar el archivo presiona “Aplicar estilo a los píxeles” — el estilo se convierte en la imagen de la capa (deshacible).

### Capas de corrección

“Capa → Nueva capa de corrección”: **mapa de degradados** (brillo → color por puntos de parada; preajustes, “Invertir”), **niveles**, **tono/saturación**, **brillo/contraste**, **invertir**, **posterizar**, **umbral**. Tal capa no tiene píxeles: recoloriza todo lo que está debajo en su carpeta (a nivel superior también el papel blanco del lienzo, como en Clip Studio); con recorte — solo la capa debajo. Opacidad, modo de fusión y máscara funcionan como en una capa normal; solo puedes pintar en su máscara. Los ajustes están en la misma ventana “Estilo y corrección de capa…”. “Combinar con la inferior” aplica la corrección a los píxeles de la capa inferior. En `.sai2` las capas de corrección y estilos se guardan en bloques propios de GrazySAI: SAI muestra una capa vacía y la imagen sin el estilo, pero la imagen aplanada del archivo los incluye.

### Capas de trazos y formas

- **Capa de líneas**:
  - el lápiz dibuja curvas, no píxeles;
  - al levantar el lápiz, el trazo se convierte en una ruta con puntos de control y presión, como en SAI.
- **Herramientas de líneas** (en el panel cuando está seleccionada una capa de líneas):
  - Lápiz (N);
  - Línea y Curva — los clics colocan puntos y la ruta pasa recta o suavemente por ellos: doble clic o Enter finaliza, Esc cancela, Ctrl+Z elimina el último punto;
  - Borrador (E) — elimina toda una ruta;
  - Grosor — establece el tamaño del pincel;
  - Color — recoloriza con el color principal;
  - Edit (I) — arrastre un punto de control; un clic en un punto lo selecciona (o lo deselecciona). Arrastrar un punto seleccionado mueve todos los seleccionados. Las curvas y los puntos se dibujan sobre el lienzo como en SAI: los puntos son puntos verdes, los extremos son rombos amarillos y los puntos seleccionados son círculos grandes. “Selection → Seleccionar puntos de control en la selección / Seleccionar trazos con la selección” toman los puntos (o las trazas completas) bajo el contorno de la selección y sueltan el contorno; “Deseleccionar todos los puntos de control” los limpia;
  - Pressure (P) — arrastre un punto de control hacia arriba o hacia abajo.
- **Capa de forma**: “Curva” crea una forma a partir de los puntos clicados, como la línea de trazado y la curva; “Color” recolora la forma clicada con el color principal; “Editar” arrastra los nodos. O seleccione un rectángulo, elipse o triángulo en el panel y arrastre sobre el lienzo.
- **Herramientas de mapa de bits**: pinceles, relleno y filtros no editan estas capas. “Capa → Rasterizar capa” convierte la capa en normal.
- **Guardar**: las curvas se guardan en `.sai2` como curvas.

<a id="chapter-11"></a>

## Selección y desplazamiento

Una selección limita dónde actúan los pinceles, rellenos y filtros. Lo seleccionado puede copiarse, moverse y transformarse.

### Selección

| Herramienta | Uso |
|---|---|
| Rectángulo (M) | Arrastre; un clic sin arrastrar deselecciona |
| Lazo (L) | Dibuje alrededor. Con “poligonal” en la configuración de la herramienta, los clics colocan esquinas, Enter o un doble clic cierra, Esc cancela; “Suavizado de bordes” da un borde suave o escalonado |
| Varita mágica (W) | Clic; la tolerancia está en el panel |
| SelPen y SelErs | Pinte la selección con un pincel |

- Shift — añadir a la selección, Alt — restar, Shift+Alt — mantener la intersección.
- Ctrl+A — seleccionar todo, Ctrl+D — deseleccionar, Ctrl+H — ocultar o mostrar el contorno.
- El menú “Selección” tiene invertir; “Expandir selección” y “Contraer selección” por 1–25 px con vista previa (las esquinas se cortan a 45°, como en SAI); dilatar y erosionar por 1 px.
- Pinceles, relleno, filtros y Delete actúan solo dentro de la selección.

### Portapapeles

- **Ctrl+C** copia el dibujo de la capa dentro de la selección (sin ella — todo), **Ctrl+X** corta, **Ctrl+V** pega como una nueva capa por encima de la actual (nuestra propia copia aterriza en el mismo lugar, una imagen de otro programa en medio del lienzo); Trasladar está activado después de pegar. Como en SAI.
- “Editar → Copiar según los límites de la selección” copia todo el rectángulo de selección, sin el borde suave.
- “Archivo → Lienzo desde el portapapeles” (Ctrl+B) crea un nuevo lienzo del tamaño de la imagen del portapapeles.

### Mover y transformar

- **Mover**: la herramienta Trasladar, Ctrl + arrastrar con cualquier herramienta, o las teclas de flecha, como en SAI: Ctrl+flechas corta la parte seleccionada y la mueve con el contorno, Alt+flechas mueve solo el contorno de la selección; sin selección ambos mueven la capa (por 1 px; con Shift — por 10).
- **Transformar (Ctrl+T)**:
  - esquinas y puntos medios de los lados — tamaño;
  - Ctrl + esquina — deformación libre (cada esquina por separado);
  - el panel tiene los modos de SAI: “libre”, “Cambiar tamaño”, “Deformar” (esquinas sin Ctrl), “Girar”; “Perspectiva” 0–100 — 0 estira uniformemente (bilineal), 100 añade perspectiva;
  - arrastrar dentro del marco — trasladar, fuera — rotar;
  - el método de remuestreo está en el panel;
  - **Malla y Cuadrícula** (deformación de cuadrícula de SAI 2 2026): una cuadrícula de nodos yace sobre la imagen — División 2×2…5×5 o la suya propia hasta 32×32. Con Malla los nodos tiran de la imagen suavemente (la imagen no llega al nodo), con Cuadrícula la imagen pasa a través de los nodos. Arrastre los nodos; dentro — mueva toda la cuadrícula. Superposición: donde la imagen se dobla sobre sí misma — Sobrescribir o Mezclar. Si el marco ya se había movido, se aplica primero y la cuadrícula yace sobre el resultado;
  - Intro — aplicar, Esc — cancelar.

<a id="chapter-12"></a>

## Lienzo y vista

El **lienzo** es el área de trabajo de una imagen. La **vista** es cómo la ve: zoom, rotación, volteo. La vista puede cambiarse de cualquier manera sin alterar la imagen.

### Zoom, desplazamiento y rotación

- **Ver**:
  - rueda del ratón — zoom en el cursor; Espacio o el botón central + arrastrar — desplazamiento;
  - Herramienta Zoom: haga clic para hacer zoom hacia adentro, Alt + clic para hacer zoom hacia afuera; habilite el arrastre izquierdo y derecho en Opciones para un zoom suave alrededor del punto donde se inició el arrastre;
  - Shift+PageUp / Shift+PageDown — rotar 15°, Shift+Home — restablecer el ángulo;
  - H — invertir la vista.

La rotación y la inversión de la vista cambian solo la visualización, no la imagen.
- **Girar vista** es una herramienta: arrastre sobre el lienzo, doble clic para restablecer; el ángulo y los botones de rotar también están en el explorador.
- “Ver → Cuadrícula de píxeles (desde 800 %)” — finas líneas entre los píxeles del lienzo al 800% de zoom y por encima.
- “Ver → Modo envolvente (el lienzo se repite)” — el lienzo se muestra en mosaico 3×3, y un trazo que sale de un borde continúa desde el opuesto: útil para texturas sin costuras. Relleno, selección y filtros funcionan como de costumbre.

### Segunda vista del dibujo

- “Ver → Nueva vista” añade otra pestaña del mismo lienzo con su propio zoom, posición, rotación y espejo (la pestaña muestra el número de vista). Cerrar una vista mantiene el lienzo mientras otra vista de él esté abierta. Una tecla puede asignarse en Atajos.
- “Ver → Nueva vista flotante” abre una segunda ventana sobre el mismo lienzo con su propio zoom, posición, rotación y espejo; puede pintar en ella.
- “Ventana → Imagen de referencia…” (o arrastre una imagen sobre la ventana con Ctrl) — una imagen de referencia en su propia ventana pequeña sobre el lienzo. El control deslizante “opacidad” hace que la ventana sea transparente para que el lienzo se vea debajo; “Zoom” o la rueda sobre la imagen la redimensiona; el cuentagotas o Alt + clic elige un color; arrastre la ventana para moverla. Pueden estar abiertas varias.
- El final del menú Vista lista los lienzos abiertos para cambiar a ellos. “Archivo → Recientes → Vaciar la lista”.

### Tamaño y fondo del lienzo

El lienzo más grande en la ventana del programa es de 30000×30000 puntos. Archivos `.sai2` más grandes (hasta 100000×100000, como en SAI 2) pueden convertirse con GrazySAI Convert. Al hacer zoom hacia afuera, los lienzos grandes se muestran como copias reducidas, lo que consume poca memoria.

- El menú “Lienzo”:
  - cambiar resolución (la imagen se reescalona);
  - cambiar tamaño del lienzo (la imagen no se escala, ancla 3×3);
  - invertir;
  - rotar 90°;
  - “Convertir a escala de grises…” — todas las capas se vuelven grises (con una advertencia; solo Deshacer recupera el color).
- “Archivo → Nuevos” tiene tamaños predefinidos: elige uno de la lista, “+” añade el tamaño actual, “Editar” asigna al predefinido el tamaño actual, ↑ ↓ reordenar, “Eliminar…”; el nombre del predefinido se edita abajo.
- “Lienzo → Recortar lienzo por la selección” hace que el lienzo coincida con el rectángulo de la selección.
- “Lienzo → Fondo”, como en SAI: transparente (mostrado como un ajedrez claro u oscuro, blanco, negro o tu color) u opaco blanco, negro o tu color; “Color de fondo del lienzo”. El fondo se guarda en `.sai2` de la misma forma que SAI.
- “Lienzo → Color de efectos de capa” establece cómo los efectos de borde y las texturas de papel tinte una capa: Normal, Vivid, Deep, Multiply, Ver.1 Like. Se aplica a todo el lienzo y se guarda en `.sai2`.

<a id="chapter-13"></a>

## Reglas y simetría

Una regla guía un trazo. La simetría lo repite como imagen especular.

### Regla

“Regla → Mostrar regla” (Ctrl+R). Mientras se muestra la regla, cada trazo se alinea completamente sobre ella, dondequiera que comience.

- **Lineal**: una banda translúcida; la línea es su borde. Ctrl + arrastrar la banda para moverla; con “Bloquear pivote” — para rotarla alrededor del pivote (la cruz).
- **Elipse**: un anillo; los trazos se alinean en su borde exterior. Manteniendo Ctrl se muestra un marco: dentro — mover, fuera — rotar, un lado o una esquina — estirar.
- **Perspectiva: 1, 2 o 3 puntos**: el horizonte, rayos desde los puntos de fuga (verde, azul, rojo) y guías a través del cursor. Un trazo se ejecuta en línea recta desde donde comienza hacia el punto de fuga al que apunta su primer movimiento (un punto también da horizontales y verticales, dos puntos dan verticales). Ctrl + arrastrar un punto de fuga para moverlo. Nuestra propia versión: no se guarda en el archivo.
- **Líneas paralelas**: la misma banda que Recta, pero el trazo va en línea recta, paralelo a ella, desde donde comienza.
- **Elipses concéntricas**: el mismo anillo que Elipse, pero el trazo sigue la elipse con el mismo centro, forma y inclinación a través del punto de inicio.
- **Punto de fuga (rayos)**: el trazo va en línea recta desde su origen hacia el punto; Ctrl + arrastrar mueve el punto. Una guía a través del cursor muestra hacia dónde irá el trazo.
- “Ignorar regla” (menú o botón de la barra rápida) — dibujar libremente sin ocultarla; “Restablecer regla” — volver a colocarla en el centro de la vista.

### Simetría

“Regla → Simetría” repite cada trazo reflejado: “Izquierda ↔ derecha”, “Arriba ↔ abajo” o “Ambos ejes” (el eje es el centro del lienzo, mostrado discontinuo). Funciona para todos los pinceles, el lápiz de selección y las máscaras. **Radial** — 1–20 partes alrededor de un centro: “Con reflejo” genera tantos ejes como partes (2N copias), sin él N copias rotadas; “Ángulo” gira el primer eje, “Centro” es un punto del lienzo. Estos ajustes se mantienen por el programa, no en `.sai2`.

<a id="chapter-14"></a>

## Filtros

El menú “Filtro”; con una selección el filtro actúa solo sobre la parte seleccionada. Se abre una ventana de filtro con los ajustes de la última vez (incluso después de Cancelar); “Restablecer” restaura los valores por defecto. La vista previa se calcula en segundo plano, por lo que la ventana no se congela.

- **Tono y saturación** (Ctrl+U), con un modo “colorear”.
- **Brillo y contraste** (y color “Profundidad”).
- **niveles** (puntos negro y blanco de entrada y salida, gamma) y **Curvas** (tono a través de una curva con dos puntos, como la curva de presión).
- **Desenfoque gaussiano** (radio 0.1–40) en el submenú Desenfoque; junto a él, como en Clip Studio Paint: Promedio, Desenfoque y Desenfoque más, Desenfoque de lente (bokeh), Movimiento, Radial y Rotación, Suavizado.
- **Enfocar**, **Enfocar más**, **Máscara de enfoque** (radio, cantidad, umbral) en el submenú Nitidez.
- **Quitar polvo** (pequeños puntos o agujeros hasta un tamaño) y **Ajustar grosor de línea** (adelgazar o engrosar 1–20 px) en el submenú Corrección.
- **Mediana** (Corrección, radio 1–5): elimina puntos aislados sin desenfocar los bordes.
- Efecto: aberración cromática, ruido, mosaico, cristalizar, película retro; Renderizado: Ruido de Perlin (el patrón reemplaza el contenido de la capa).
- Dibujo con lápiz (grosor, oscuridad, hachurado, mantener color) y Artístico (trazo, niveles de brillo, contornos) en el submenú Efecto.
- Distorsionar: Pinza, Ondulación, Lente de ojo de pez, Coordenadas polares, Onda, Remolino; el centro y el radio se establecen con deslizadores.

Los cambios se reflejan en el lienzo de inmediato. “Aceptar” aplica, “Cancelar” deshace.

<a id="chapter-15"></a>

## Animación y marioneta

La animación es una carpeta de animación con capas como fotogramas (cels) y una línea de tiempo que decide qué fotograma se muestra. La marioneta deforma una imagen con clavijas; las claves en la línea de tiempo convierten eso en movimiento.

### Animación y línea de tiempo

Al igual que en Clip Studio Paint. “Animación → Nueva carpeta de animación” crea una pista de carpeta con el primer cel “1” y abre la ventana “Línea de tiempo”. Las capas dentro de la carpeta son cels; “Nuevo cel” añade el siguiente y lo coloca en el fotograma actual. Un cel se mantiene hasta la siguiente clave; haz clic derecho en una celda de la línea de tiempo para elegir qué cel muestra desde ese fotograma, “Fotograma vacío”, “Quitar clave”, “Copiar cel” y “Pegar cel” (una copia de la capa como un nuevo cel en ese fotograma); todo deshacible. Una clave puede arrastrarse a otro fotograma, con **Alt** se copia. Hacer clic en la regla o en una celda va a ese fotograma (su cel se selecciona). Solo puedes pintar en el cel mostrado en el fotograma actual. Una capa movida fuera de la carpeta o eliminada deja fotogramas en blanco en sus claves.

La ventana tiene ir al inicio, anterior, reproducir/pausar, siguiente, ir al final, “Bucle”, **Piel de cebolla** (cels vecinos semitransparentes y con tinte: los anteriores rojos, los posteriores azules; cantidad, opacidad y colores en “Animación → Ajustes de Onion skin…”), “Línea de tiempo” (apagado — todos los cels de la carpeta son visibles), tasa de fotogramas, cantidad de fotogramas y el rango de reproducción.

“Animación → Exportar animación”: **GIF**, **APNG** (PNG animado en color completo), **Fotogramas PNG…** (un archivo por fotograma) y **Vídeo MP4** — solo cuando ffmpeg está instalado (de lo contrario el elemento está deshabilitado). Se exporta el rango de reproducción, sin piel de cebolla. En `.sai2` las claves y la configuración de la línea de tiempo viven en el bloque propio de GrazySAI en la carpeta de animación; SAI muestra la carpeta con todos sus cels.

### Marioneta (Puppet)

Similar a Marioneta en After Effects. “Capa → Marioneta (Puppet)…” → “Convertir en marioneta”: se construye una malla triangular a lo largo del contorno de la imagen de la capa (**Expansión** — margen alrededor del contorno, **Densidad** — finura de la malla); los clavos arrastran la malla y la imagen se deforma “tan rígidamente como sea posible” (las partes no se estiran innecesariamente). Un clic sobre la imagen coloca un clavo del tipo elegido:
- **Posición** — un punto que arrastras;
- **Estirón** — no se mueve, endurece la zona (**Cantidad**, **Alcance** — radio);
- **Flexión** — rotación y escala de la zona alrededor de sí (arrastrar para rotar), su posición se ajusta automáticamente;
- **Avanzado** — punto, rotación y escala;
- **Superposición** — qué aparece delante cuando las partes se superponen (**Delante**, **Alcance**).

Un clavo mueve toda la malla, el segundo la rota (y estira) alrededor del primero, a partir del tercero la malla se flexiona. Arrastrar un clavo establece una clave en el fotograma actual de la línea de tiempo; entre claves el movimiento es suave. Una marioneta tiene su propia pista de línea de tiempo: los rombos marcan los fotogramas con claves; clic derecho para “Poner clave”, “Quitar clave”, “Copiar clave”, “Pegar clave”; un rombo puede arrastrarse y, con Alt, se copia. **Ctrl + arrastrar** registra el movimiento fotograma a fotograma en tiempo real (los fotogramas avanzan al ritmo de la línea de tiempo). No puedes pintar sobre una marioneta — “Quitar marioneta” restaura la imagen original. La exportación de animación vuelve a calcular la marioneta para cada fotograma. En `.sai2` la imagen fuente y los clavos se conservan en el bloque propio de GrazySAI; SAI visualiza la imagen del fotograma actual.

<a id="chapter-16"></a>

## Capa 3D

“Capa → Nueva capa 3D…” (o “Archivo → Abrir”, o arrastrar el archivo a la ventana) convierte un modelo glTF (`.glb`, `.gltf`), VRM (VRoid), OBJ, FBX, PMX (MikuMikuDance) o COLLADA (`.dae`, SketchUp) en una capa: una figura para proporciones, un objeto, una habitación, una calle. No hay modelos incluidos — trae los tuyos. Los FBX provienen de Cinema 4D, Maya, 3ds Max, Blender, Daz, Mixamo: se leen el esqueleto, los morfing (blend shapes), los materiales y las texturas — incrustados o junto al archivo (también en la carpeta `<name>.fbm`); los ejes y unidades se convierten automáticamente. Los PMX traen huesos, morfing de vértices y texturas desde carpetas junto al archivo según las rutas en el archivo (física y morfing de huesos no se leen; guarda de nuevo un antiguo `.pmd` en PMX Editor). Los COLLADA traen nodos, mallas, colores de materiales y texturas; las mallas con skinning llegan en su pose de enlace, sin huesos. Desde Cinema 4D usa “Archivo → Exportar → FBX” (o glTF). Las mallas glTF comprimidas (Draco, meshopt) no se leen — guarda el modelo sin compresión.

La ventana “3D” se abre sola cuando se selecciona una capa 3D (de nuevo — “Capa → Ventana 3D”):

- “Mouse sobre lienzo”: **cámara** — arrastrar para orbitar, con Shift para mover, con Ctrl para hacer zoom; **pose** — las articulaciones aparecen como puntos; agarrar una y arrastrar: el hueso después de ella gira hacia el puntero (el codo dobla el antebrazo, el hombro todo el brazo); **pintura** — el mouse funciona como de costumbre.
- “cámara”: orbitar, inclinar, distancia, campo de visión (más pequeño — perspectiva “teleobjetivo” plana, más grande — “gran angular”), horizonte, “Encuadrar”.
- “Visualización”: color y luz (los colores y texturas del modelo), figura de arcilla (ideal para copiar formas), silueta, contorno; dirección de la luz, color y grosor de línea.
- “Objetos”: una escena puede contener varios modelos (“Añadir…”), cada uno con su propia posición, rotación y tamaño.
- “Articulaciones y partes”: el árbol del modelo; la casilla oculta una parte; la articulación seleccionada tiene ángulos exactos X, Y, Z, “Restablecer”, “Restablecer toda la pose”; las partes de la escena sin esqueleto se pueden mover.
- “Morfos (forma)”: formas integradas en el modelo (peso, expresiones faciales, etc.).
- **Poses**: “Reflejar pose” intercambia los lados izquierdo y derecho (articulaciones con “Left/Right”, “.L/.R”, “_L/_R” en el nombre); “Guardar pose…” guarda la pose bajo un nombre (en la carpeta `poses` de la configuración; funciona con otro modelo que tenga los mismos nombres de articulaciones); “Usar pose” lista las guardadas (✕ elimina).
- **arrastrar el extremo**: en el modo “pose” cambia “rotar articulación / arrastrar el extremo”. En el segundo modo agarras una mano, pie u otra articulación: sigue el puntero y las dos articulaciones superiores (antebrazo y brazo, pantorrilla y muslo) giran por sí solas.
- **Cámara desde la regla de perspectiva**: muestra “Regla → Perspectiva: 2 puntos” (o 1 punto), coloca los puntos de fuga en tu dibujo y pulsa “Según la regla de perspectiva” — la inclinación del horizonte, la inclinación de la cámara, la rotación y el campo de visión siguen (dos puntos son los ejes X y Z del modelo, uno es Z).
- **A líneas**: en la ventana “3D”, sección “Ver” → “A líneas” crea una nueva capa de trazos sobre la capa 3D: el contorno del modelo, aristas y pliegues (caras en ángulo por encima de “Pliegue desde”) como curvas; las líneas ocultas se eliminan. Color y grosor como en el contorno. Las curvas se editan con las herramientas de trazos.

Cada edición es un paso de deshacer (Ctrl+Z). Pinta en una capa normal por encima; “Capa → Rasterizar capa” convierte la capa 3D en una imagen normal. El modelo se guarda dentro de `.sai2`; SAI 2 abre ese archivo y muestra la última imagen de la capa. Una capa 3D puede excluirse del registro de proceso como cualquier capa.

<a id="chapter-17"></a>

## Biblioteca de pinceles

Los pinceles de otros programas se recogen en la **biblioteca** — la carpeta propia del programa (`library/` en la carpeta de configuración; los archivos originales también se copian allí, dentro de `originals/`).

- **Añadir…**: arrastre archivos de pinceles sobre la ventana del programa — `.saitdat`, `.saitgrp` y `.ini` + `.bmp` (formas dispersas, SAI 2), `.sut`, `.bfps` (Clip Studio Paint), `.kpp`, `.bundle` (Krita), `.abr` (Photoshop), `.gbr`, `.gih` (GIMP), `.gsbrush`, `.gsbrushes` (GrazySAI) — **muchos a la vez o una carpeta entera** (las subcarpetas también se buscan). Lo mismo con “Archivo → Abrir” o el botón “Añadir…” en la ventana de la biblioteca (se pueden seleccionar varios archivos). Un pincel de un conjunto que ya existe no se añade dos veces. Con Shift, un pincel de imagen de GIMP o Photoshop sigue convirtiéndose en la punta del pincel actual.
- **La ventana** “Ventana → Biblioteca de pinceles…” (disponible cuando la biblioteca tiene pinceles; se abre sola al crear uno nuevo tras añadir). Como el panel de preajustes de Krita, la paleta de materiales de Clip Studio y el panel de pinceles de Photoshop: secciones a la izquierda — “Todos”, “Favoritos”, “Nuevos”, “Origen” (Clip Studio, Krita, Photoshop, GIMP, GrazySAI), “Conjuntos” (por archivo original), “Etiquetas”; arriba, búsqueda por nombre, conjunto y etiqueta, tamaño de tarjeta, vista “Tarjetas” o “Lista”; una tarjeta muestra una muestra de trazo, el nombre, el origen y el conjunto (un punto — nuevo, una estrella — favorito).
- **Ventana aparte** (por defecto) — su propia ventana del sistema: muévala a otro monitor y active “Siempre encima”; si está desmarcada, es una ventana flotante dentro del programa.
- Haga clic en una tarjeta para seleccionarla (abajo — nombre y etiquetas separadas por comas); **doble clic** o “Poner en la cuadrícula” coloca el pincel en la cuadrícula, en la pestaña “Biblioteca”, y lo selecciona (de nuevo — solo se selecciona). Clic derecho — “A favoritos”, “Quitar de la biblioteca”.
- Para eliminar un **conjunto completo**, haga clic en “×” junto a su nombre en “Conjuntos” y confirme. Sus pinceles se eliminan de la biblioteca; las copias de respaldo de los archivos importados en `originals/` permanecen.

Las herramientas personalizadas de SAI 2 (2020+) residen en “Documents\SYSTEMAX Software Development\SAIv2\settings\ custool”: `nrm` para capas normales, `ink` para trazos y `shp` para formas. Un archivo `.saitdat` es una herramienta, `_N.saitgrp` un grupo (pestaña); puedes soltar la carpeta completa `custool` o una carpeta de pestaña. Se mantienen: el tipo (lápiz, pincel, agua, marcador, dispersión, etc.), tamaño, tamaño mínimo, densidad, paso de dureza, presión, amplificación de presión y densidad “Ver.1”, mezcla, dilución, persistencia, umbral de desenfoque, forma (mancha, cerdas) y textura — por nombre desde la carpeta de SAI 2 (`brushfom`, `brushtex`). El lápiz de trazo, línea y curva se convierten en pincel con los mismos ajustes y cambian a su herramienta en una capa de trazo; borrador, peso, color, editar, presión y curva de forma son botones del panel. Las herramientas de trazo binario no se convierten. Las formas dispersas de SAI 2 (`settings\scatter\name.ini` y `name.bmp`) se convierten en pinceles de Dispersión con esa forma y ajustes.

Los pinceles `.abr` de Photoshop (versión 6 en adelante) llegan con sus ajustes: tamaño, espaciado, dureza de pincel redondo, ángulo de punta y redondez, presión en tamaño y opacidad, dispersión, cantidad, vibración de tamaño/ángulo/redondez, dinámica de color (los pinceles con dispersión o vibración se convierten en pinceles de Dispersión). Se omiten textura, pincel dual, ruido y bordes húmedos.

Las puntas `.svg` (Krita y cualquier imagen SVG) se leen como puntas: negro es pintura.

Pinceles de Krita: un preset `.kpp` o un pack `.bundle` se abren igual — “Archivo → Abrir” o arrastrar y soltar; los pinceles van al final de la cuadrícula (todos de un pack). Se mantienen: tamaño, opacidad y flujo, dureza de pincel redondo (“Fade”), espaciado, presión en tamaño y opacidad (el extremo bajo de la curva), borrador, difuminado y una punta de imagen (`.png`, `.gbr`, `.gih`) con su rotación. La punta se busca en el pack, junto al preset, en una carpeta `brushes` y en los packs de Krita de este equipo. Se omiten pincel enmascarado, textura, dispersión y otros sensores de Krita; la barra de estado lista lo omitido.

Pinceles de Clip Studio Paint: un pincel exportado `.sut` (en CSP: Sub tool palette → menú → “Export sub tool”) o la paleta `BrushPreset.bfps` abierta con “Archivo → Abrir” o mediante arrastrar y soltar. Se transfieren: tamaño (milímetros a 350 dpi), opacidad y flujo (en densidad), dureza (al paso más cercano), espaciado fijo, presión sobre tamaño y opacidad, mezcla de color y la textura de papel de un `.sut` (almacenada en la carpeta de configuración bajo `brushtex`). La punta de imagen se extrae de la miniatura de material de CSP (una aproximación). Lo que GrazySAI no tiene —spray, pincel dual, grosor de punta, borde acuarela— se omite, y la barra de estado lo indica. El trazo se parece al de CSP pero no es idéntico: los motores difieren. Una paleta `.bfps` no tiene imágenes (hace referencia a materiales de CSP), por lo que solo se transfieren los ajustes.

### Archivos de pinceles personalizados

Pinceles propios: clic derecho en una celda de la cuadrícula → “Guardar pincel…” (un archivo `.gsbrush`) o “Archivo → Guardar conjunto de pinceles…” (todas las herramientas de la cuadrícula — `.gsbrushes`). El archivo contiene todos los ajustes, la punta de imagen, la textura y un trazo de muestra; ábrelo con “Archivo → Abrir” o mediante arrastrar y soltar —los pinceles van al final de la cuadrícula. Las manchas y cerdas de la carpeta de SAI viajan solo por nombre. Estructura del archivo: `docs/35-gsbrush-format.md`.

<a id="chapter-18"></a>

## Taller de pinceles (GrazySAI Studio)

El taller es un programa independiente donde se crea y prueba un pincel o complemento sin tocar una imagen.

Paso a paso: creación y compartición de un pincel — [docs/37-brushes-guide.es.md](37-brushes-guide.es.md).

Un programa independiente junto a GrazySAI: `GrazySAI-Studio` (`GrazySAI-Studio.exe` en Windows). Allí se crea un pincel y se prueba al instante, sin tocar el programa de pintura.

- A la izquierda — ajustes: nombre, tipo (lápiz, pincel, acuarela…), tamaño y densidad con presión, dureza, espaciado, mezcla, punta (una imagen, pinceles de GIMP o “Crear”: círculo, cuadrado, spray, tiza), rotación y grosor, textura, dinámica “input → curve → parameter”.
- En el centro — la tira de prueba: el trazo de muestra se redibuja en cada cambio, y en el resto de la tira puedes dibujar con el ratón (presión desde el control deslizante “Presión del ratón”) o con un lápiz. “Limpiar” la borra.
- “Guardar” / “Guardar como” — un archivo de pincel `.gsbrush` que puedes compartir.
- **“Exportar a GrazySAI”** — el pincel aparece inmediatamente en GrazySAI en ejecución (al final de la cuadrícula, etiquetado como “Studio”); exportar de nuevo lo reemplaza en lugar de añadir uno nuevo. No es necesario cerrar ninguno de los dos programas. El pincel se mantiene en la carpeta de configuración bajo `brushes/dev/`.
- Puedes arrastrar una imagen o un archivo de pincel sobre la ventana del taller.

La pestaña **“Complemento”** es para plugins: `plugin.txt` y `main.lua` en el editor de la izquierda, “Prueba” a la derecha — elige un comando, configura sus campos y pulsa “▶ Testar en la imagen de muestra” para ver “antes” y “después”, el registro y un error con su número de línea. “Nuevo desde ejemplo” (invertir, cuadrícula, ruido), “Guardar” (`.gsplugin`) y **“Exportar a GrazySAI”** — el plugin aparece inmediatamente en el menú “Complementos” de GrazySAI en ejecución (carpeta `plugins/dev/`).

<a id="chapter-19"></a>

## Complementos

Un plugin añade comandos al menú “Complementos” (un archivo `.gsplugin`). Para instalar: “Archivo → Abrir” o arrastrar el archivo sobre la ventana → una ventana con la descripción → “Instalar”. Un comando con parámetros abre una pequeña ventana (deslizadores, casillas de verificación, opciones) → “Aceptar”. El plugin modifica la capa actual (o crea nuevas) y se ejecuta en un entorno aislado: sin acceso a archivos, red o al sistema, con límites de memoria y tiempo; todo se puede deshacer. “Complementos → Gestionar complementos…” — la lista, eliminación, errores y el registro; “Abrir carpeta de complementos” — `plugins/` en la carpeta de configuración. Cómo escribir el tuyo — [docs/36-plugins.es.md](36-plugins.es.md), ejemplos — `plugins/examples/` en el repositorio.

<a id="chapter-20"></a>

## Archivos y formatos

El formato de trabajo es `.sai2`: contiene todas las capas, máscaras, efectos y (para nuestra animación, marioneta, capas 3D y estilos) bloques propios que SAI 2 omite y muestra el resto de la imagen. PSD y OpenRaster con capas son para intercambio, y PNG, JPEG y otras imágenes son para publicación.

### Pestañas y archivos recientes

Cada lienzo tiene su propia pestaña en la parte inferior de la ventana, como en SAI: “Nuevos”, “Abrir” y “Lienzo desde el portapapeles” abren una nueva pestaña (un lienzo vacío sin tocar es reemplazado). Haga clic en una pestaña para cambiar a ella; la cruz, el botón central o Ctrl+W (“Archivo → Cerrar”) la cierran, preguntando primero si hay cambios no guardados. La recuperación de fallos mantiene una copia del lienzo activo. La ventana “Nuevos” recuerda el último tamaño, también después de un reinicio.

“Archivo → Recientes” lista los últimos 10 archivos abiertos o guardados.

### Ventanas para abrir y guardar archivos

**Visor de archivos**, como en SAI: “Archivo → Abrir/Guardar mediante Visor de archivos…”, y con “Usar siempre el explorador de archivos” marcado también las habituales Abrir y Guardar como. La ruta como una cadena de carpetas, Explorador y Marcadores a la izquierda, miniaturas de imágenes a la derecha (`.sai2`, `.clip`, `.psd`, `.ora` e imágenes; almacenado en caché en la carpeta de configuración). Botones: arriba (Backspace), actualizar, nueva carpeta, renombrar, eliminar (a la papelera en Linux), marcar la carpeta actual; Vista (miniaturas o lista), Orden (nombre, fecha, tamaño), Tipo. Doble clic abre; Enter es Aceptar, Esc cancela.

“Abrir”, “Guardar como” y “Exportar…” muestran la ventana del sistema: Explorador de archivos en Windows, el diálogo nativo del escritorio en Linux (KDE, GNOME). Sin él, aparece una ventana simple con la ruta del archivo.

### Formatos de lectura y escritura

| Formato | Abrir | Guardar |
|---|---|---|
| `.sai` (PaintTool SAI 1) | Sí: capas raster, carpetas, opacidad y modos de fusión; se saltan las capas de trazos y máscaras | “Guardar como” a `.sai2`, PSD o OpenRaster; el original `.sai` no se sobrescribe |
| `.sai2` | Sí (Ctrl+O) | Ctrl+S, Shift+Ctrl+S (en el mismo formato que SAI 2) |
| `.psd` | Sí (RGB y escala de grises, 8 y 16 bits, máscaras de capa) | “Guardar como” o “Exportar → PSD”: con capas, carpetas, modos |
| `.psb` | Sí (igual que `.psd`) | “Guardar como” o “Exportar → PSB”: documento grande de Photoshop, lados hasta 300.000 px |
| `.ora` (OpenRaster — Krita, GIMP, MyPaint) | Sí, con capas y carpetas | “Guardar como” o “Exportar → OpenRaster”: capas, carpetas, modos, opacidad |
| `.png`, `.jpg`, `.bmp`, `.tga`, `.tiff`, `.webp`, `.qoi` | Sí, como una sola capa | “Archivo → Exportar…” (imagen aplanada; JPEG a calidad 92, WebP sin pérdida) |
| `.gsbrush`, `.gsbrushes` (pinceles propios) | Sí: en la biblioteca de pinceles | Clic derecho en una celda → “Guardar pincel…”, “Archivo → Guardar conjunto de pinceles…” |
| `.sut`, `.bfps` (pinceles de Clip Studio Paint) | Sí: en la biblioteca de pinceles | — |
| `.kpp`, `.bundle` (pinceles de Krita), `.gbr`, `.gih` (pinceles de GIMP), `.abr` (pinceles de Photoshop) | Sí: en la biblioteca de pinceles | — |

### Guardar para otros programas

“Archivo → Guardar con número” guarda junto al archivo bajo el siguiente número libre: `picture.sai2` → `picture_001.sai2`, `picture_009.sai2` → `picture_010.sai2`.

“Ayuda → Opciones…” tiene “PSD y PSB — 16 bits por canal”: GrazySAI trabaja con 15 bits por canal en su interior, y un archivo de 16 bits mantiene degradados suaves sin escalones de 8 bits; se incrusta un perfil sRGB para que otros programas no interpreten la imagen como lineal (verificado en Krita). El archivo es notablemente más grande.

Los modos Brillo, Sombra, Sombra/Brillo, Quemar, Clarificar y Quemar/Clarificar de SAI no existen en PSD — normalmente se sustituyen por los modos de Photoshop más cercanos, y el aspecto cambia ligeramente. “PSD y PSB: mantener el aspecto exacto” escribe dichas capas como capas normales que contienen el resultado final (lo que hay debajo de la capa junto con ella): el aspecto es el mismo, pero el modo ya no puede cambiarse en otro programa. Las capas dentro de carpetas no de paso transparente se escriben como de costumbre.

Las máscaras de capa se escriben en `.psd`/`.psb` (no en `.ora`). Papel, efectos de capa, estilos de capa y curvas no van a `.psd` ni a `.ora` (la capa se escribe como píxeles); otros programas muestran una capa recortada en `.ora` como una normal.

### Marca de agua

“Archivo → Marca de agua…” — texto (tu fuente y color) o una imagen (PNG con transparencia, etc.), posición (una esquina, el centro o por toda la imagen), tamaño, opacidad, margen; una vista previa sobre la imagen. Con “Añadir en exportación de imagen…” la marca va a las exportaciones de imagen (PNG, JPEG, WebP, BMP, TGA, TIFF, QOI); nunca se escribe en la imagen en sí, `.sai2`, `.psd` o `.ora`.

### Grabación del proceso de dibujo

Algunos clientes solicitan pruebas de que usted pintó la imagen personalmente. “Archivo → Grabación del proceso → Iniciar grabación” escribe cada paso (trazo, relleno, cambio de capa, deshacer) en un archivo junto a la imagen: `picture.sai2` → `picture.sai2.gsrec`. Hasta que se guarda la imagen, la grabación vive en la carpeta de configuración (`recordings`) y se traslada junto a la imagen en el primer guardado. La barra de estado muestra un “● REC” rojo y el tamaño de la grabación. Abrir una imagen que tiene una grabación la continúa automáticamente (a menos que se haya detenido desde el menú).

“Exportar vídeo…” crea una reproducción acelerada de todo el proceso como un PNG animado (se abre en un navegador web): duración, cuadros por segundo, tamaño de cuadro, cuánto tiempo mostrar la imagen terminada al final. En “Ocultar capas” marque las capas que no deben aparecer en el video (imágenes de referencia, guías) — esto funciona también para capas eliminadas a lo largo del camino (pero si una capa excluida se fusionó en una visible, su contenido aparece en el video junto con ella). “Marca de agua” coloca la marca de “Archivo → Marca de agua…” en cada cuadro. Con contraseña, el video va a un zip con cifrado AES-256: ábralo con 7-Zip, WinRAR o Keka (el Explorador de Windows no puede abrir un zip así).

El archivo `.gsrec` en sí mismo mantiene todas las capas, incluidas las ocultas — entregue a los clientes solo la exportación. Estructura de archivos — `docs/40-recording.es.md`.

<a id="chapter-21"></a>

## Conversor (GrazySAI Convert)

Un programa separado junto a GrazySAI: `GrazySAI-Convert` (`GrazySAI-Convert.exe` en Windows). Convierte un lote de archivos: suelte archivos en la ventana (o use “Añadir archivos…”), elija el formato objetivo para imágenes, modelos 3D y `.clip`, y presione “Convertir”. Los resultados van junto a los originales o en una carpeta elegida; el original nunca se sobrescribe (un conflicto de nombres añade “-converted”, nombres iguales dentro de un mismo lote reciben “-2”, “-3”).

- **Imágenes**: lee SAI 2, Clip Studio Paint `.clip`, PSD, PSB, OpenRaster, PNG, JPEG, BMP, TGA, TIFF, WebP, QOI; escribe SAI 2, PSD, PSB, OpenRaster (con capas) y PNG, JPEG, WebP, TIFF, BMP, TGA, QOI (aplanado). PSD y OpenRaster no pueden almacenar estilos de capa (borde, sombra, resplandor), por lo que se escriben como píxeles, como “Aplicar estilo”; el propio pintor ahora los guarda de la misma manera. Las capas raster, carpetas y propiedades de capa comunes de CLIP se importan. Un modelo 3D incrustado se añade como una capa separada oculta y editable: oculta la capa superior de vista previa y muestra la capa 3D para editar el modelo y la cámara. La vista de cámara original y otros objetos sin raster decodificado usan la vista previa incrustada. El archivo fuente `.clip` permanece intacto; guarda tu trabajo como `.sai2`.
- **3D desde `.clip`**: selecciona `obj` o `glb` en el selector “.clip →”. El conversor extrae mallas reales, nodos, transformaciones de partes y colores de materiales; OBJ también escribe un archivo `.mtl`. Se ha verificado la versión 2 de `catalog_object` incrustado. La pose y vista de cámara de Clip Studio, y las texturas de otras variantes de objetos 3D, no se transfieren aún.
- **Modelos 3D**: lee glTF/GLB, VRM, OBJ, FBX, PMX, COLLADA; escribe GLB (nodos, esqueleto, morfismos, texturas, colores de materiales) y OBJ con MTL y texturas PNG (la malla en su pose de reposo únicamente: OBJ no tiene esqueleto ni morfismos). Las animaciones no se transfieren — el modelo sale en su pose de reposo. Los materiales mantienen color, textura, corte alfa y doble cara. Los archivos `.blend` no pueden leerse: exporta glTF, FBX o OBJ desde Blender primero, luego convierte (por ejemplo a GLB para Cinema 4D, que lee glTF y OBJ). La salida se ha verificado importándola en Blender 5.2; no se ha probado en Cinema 4D.

Sin ventana: `GrazySAI-Convert --to psd [--out FOLDER] FILES…` (para modelos y CLIP 3D incrustado, usa `--to glb` o `--to obj`); el código de salida es 1 si algún archivo falla.

<a id="chapter-22"></a>

## Personalización

Todo lo que hace que el programa sea tuyo: opciones, atajos, búsqueda de comandos, acceso rápido, acciones automáticas, activos, la tarjeta gráfica y la recuperación.

### Opciones

“Ayuda → Opciones…”, como en SAI: propiedades de capa al hacer doble clic, zoom invertido con la rueda, teclas de tamaño de pincel por un cuarto, herramienta temporal, cambio de color y función mientras se mantiene una tecla (umbral en ms), retorno a la herramienta anterior al presionar su tecla nuevamente, protección contra movimientos accidentales de capa tras atajos Ctrl/Alt, memoria de historial e intervalo de copia de recuperación. “Clic derecho en el lienzo abre una paleta” (desactivada por defecto): colores recientes, muestras y pinceles de cuadrícula aparecen en el cursor — clic para seleccionar, Esc o un clic en otro lugar la cierra. También existe “Curva de presión del lápiz”: dos puntos en el gráfico modifican cómo responde el pincel a la presión (por encima de la línea — más suave, por debajo — más duro); “Lineal” restaura la presión tal cual. Afecta al lápiz, no al ratón.

### Atajos de teclado

Las teclas pueden reasignarse: “Ventana → Atajos de teclado…” o “Ayuda → Teclas…” (95 acciones: archivos, edición, portapapeles, vista, paneles, herramientas; buscar por nombre) — clic en la tecla de una acción, luego presionar la nueva combinación (Esc — cancelar; la tecla se toma de otra acción si estaba en uso); “Como en SAI” restaura todos los valores por defecto. Las asignaciones se guardan en la configuración. Cualquier herramienta de cuadrícula también puede obtener su propia tecla en su “Propiedades…” (clic derecho en la herramienta), como la Tecla de acceso rápido de SAI; prevalece sobre la general. Los valores por defecto son los siguientes.

| Teclas | Acción |
|---|---|
| Ctrl+Z / Ctrl+Y (Shift+Ctrl+Z) | Deshacer / rehacer |
| Ctrl+S / Shift+Ctrl+S | Guardar / guardar como |
| Ctrl+C / Ctrl+X / Ctrl+V | Copiar / cortar / pegar como nueva capa |
| Ctrl+B | Crear lienzo desde portapapeles |
| `[` / `]` | Tamaño de pincel abajo / arriba |
| Ctrl+`+` / Ctrl+`−` | Zoom |
| N, B, V, C, E | Lápiz, aerógrafo, pincel, agua, borrador (en capa de trazos: N — lápiz, E — borrador de trazos) |
| I, P | En capa de trazos: editar, presión |
| M, L, W | Rectángulo, lazo, varita mágica |
| Ctrl+A / Ctrl+D / Ctrl+H | Seleccionar todo / deseleccionar / ocultar contorno |
| Delete / Alt+Delete | Borrar / rellenar (dentro de la selección) |
| F / Ctrl+E | Transferir abajo / fusionar abajo |
| Ctrl+T, Enter, Esc | Transformar, aplicar, cancelar |
| Ctrl + flechas (con Shift — por 10) | Cortar la selección y moverla (sin selección — la capa) |
| Alt + flechas (con Shift — por 10) | Mover el contorno de la selección (sin selección — la capa) |
| Ctrl+`[` / Ctrl+`]` | Traer capa hacia adelante / enviar hacia atrás |
| Shift+Ctrl+`[` / Shift+Ctrl+`]` | Traer capa al frente / enviar al fondo |
| Alt+`[` / Alt+`]` | Seleccionar la capa superior / inferior |
| Alt+`\` | Abrir o cerrar la carpeta de capas |
| Ctrl + clic en el ojo de una carpeta | Marcar la carpeta: “Mostrar/ocultar la carpeta marcada” y “Mostrar solo la carpeta marcada” (teclas asignables) actúan sobre ella dondequiera que la capa actual esté dentro de ella |
| Ctrl + arrastrar | Mover la capa o la selección |
| Ctrl+U | Tono y saturación |
| Ctrl+R | Mostrar u ocultar la regla |
| Shift+PageUp / Shift+PageDown / Shift+Home / H | Rotar vista / resetear / invertir vista |
| X | Intercambiar color principal y de fondo |
| Alt + clic | Selector de color |
| Espacio + arrastrar | Desplazar la vista |

### Búsqueda de comandos, acceso rápido y espacios de trabajo

- **Buscar comandos…** — Ctrl + Shift + P o “Ventana → Buscar comandos…”: escribir parte de un nombre (comandos de atajo, filtros, capas de corrección, ventanas, tus acciones automáticas), Enter o un clic lo ejecuta, las flechas seleccionan.
- **Acceso rápido** — “Ventana → Acceso rápido”: un panel flotante de botones para cualquier comando. “+” añade un comando a través de la búsqueda, un clic derecho en un botón da “A la izquierda”, “A la derecha”, “Quitar”; “…” — nuevo conjunto, borrar, nombrar conjunto. Pueden existir varios conjuntos, elegidos de la lista.
- **Espacio de trabajo** — “Ventana → Espacio de trabajo → Guardar el actual…” recuerda el diseño: qué paneles se muestran y dónde, paneles separados, escala de la interfaz, tema oscuro, acceso rápido; elegir un espacio de trabajo en el mismo menú lo restaura.
- Tus propios atajos — “Ventana → Atajos…”; botones del lápiz — en los ajustes (“Tabletas”).

### Acciones automáticas

“Ventana → Acciones automáticas…” (similar a las Acciones automáticas de Clip Studio y las Acciones de Photoshop): “Nueva acción” inicia la grabación inmediatamente — utilice comandos del menú (filtros con sus configuraciones, comandos de capa, lienzo y selección, nuevas capas y capas de corrección, relleno), luego “Detener”. “Ejecutar” (o un doble clic sobre la acción) repite los pasos — desde el paso seleccionado o desde el inicio; toda la acción se deshace en un solo paso. Los pasos pueden desactivarse con su casilla de verificación, moverse, duplicarse o eliminarse; las acciones pueden duplicarse y renombrarse. El dibujo, los cambios de herramienta y deshacer no se graban. Los conjuntos de acciones son archivos `.gsact` en la carpeta `actions` de la configuración del programa — puede pasarlos a otra persona.

### Gestor de recursos

“Ventana → Administrador de recursos…” (desde SAI 2 2020+):
- **Juegos de muestras** — varias paletas de muestras; cámbielas también con la lista situada encima de las muestras.
- **Borradores** — guarde el bloc de borrador actual bajo un nombre, abra uno guardado.
- **Papel de capa, formas de pincel, texturas de pincel, puntas y formas de dispersión** — sus propios archivos de estos tipos: renómbralos, elimínelos, colóquelos en grupos. “Nuevo desde la capa actual” crea un activo desde la parte seleccionada de la capa o todo lo dibujado: negro sobre blanco, blanco sobre negro o por transparencia; también se puede crear una punta o forma de dispersión como “En color (ARGB)”: tal pincel pinta los colores de la imagen en lugar del color principal (un archivo marcador vacío `<name>.argb` se sitúa junto a la imagen).

### Tarjeta gráfica

En portátiles con dos GPUs, Windows elige la integrada para los nuevos programas. GrazySAI solicita la discreta (NVIDIA o AMD), por lo que el lienzo y los pinceles grandes son más rápidos. Puede sobrescribirla en la configuración del controlador o en “Configuración → Pantalla → Gráficos”. En Linux, elija la GPU discreta al iniciar: `DRI_PRIME=1 GrazySAI` (Intel/AMD), `__NV_PRIME_RENDER_OFFLOAD=1 __GLX_VENDOR_LIBRARY_NAME=nvidia GrazySAI` (NVIDIA).

### Configuración y recuperación

- **Opciones** se guarda al salir y se restaura al iniciar: pinceles, colores, estabilizador, tolerancia de la varita mágica, idioma de la interfaz. Dónde se guardan:
  - Windows: `%APPDATA%\GrazySAI\`;
  - Linux: `~/.config/GrazySAI/`.
- **Recuperación**:
  - cada 3 minutos, si hubo ediciones, GrazySAI guarda una copia del lienzo en segundo plano;
  - si el programa se cerró anormalmente, al iniciar de nuevo ofrece recuperar el trabajo;
  - la causa de un fallo se escribe en `crash.log` en la misma carpeta — adjúntelo a un informe de error en GitHub.

<a id="chapter-23"></a>

## Glosario

| Término | Significado |
|---|---|
| `.sai2` | Un archivo de imagen con capas; el mismo formato que SAI 2 |
| Cel | Un fotograma de animación — una capa dentro de una carpeta de animación |
| Piel de cebolla | Fotogramas vecinos mostrados bajo el actual, semitransparentes: se ve de dónde viene y hacia dónde va el dibujo |
| Pin | Un punto de una marioneta por el que se arrastra la imagen |
| Pluma de pixel art | Un pincel sin suavizado ni bordes suaves: un punto está o no está |
| Tolerancia | Qué tanto puede diferir un color del seleccionado para considerarse “el mismo” (pomo, cubeta) |
| Origen de selección | Una capa cuyos colores toman en cuenta el pomo y la cubeta junto con la actual |
| Ribete | Un efecto de capa: la pintura se engrosa a lo largo del borde, como acuarela |
| Marco, clave | Un fotograma donde se fija una posición o cel; entre claves el movimiento es suave |
| Máscara de capa | Un “plantel” invisible de una capa: negro en la máscara oculta la imagen, blanco la muestra |
| Presión | Qué fuerza se aplica con el lápiz; controla el tamaño y la densidad de un trazo |
| Punta | La imagen de la que un pincel construye un trazo |
| Carpeta de paso | Una carpeta cuyas capas se mezclan con lo que hay debajo como si la carpeta no existiera |
| Máscara de recorte | Una capa muestra solo dentro de la capa que está debajo (máscara de recorte en otros programas) |
| Rasterizar | Convertir un trazo de línea, forma, texto o capa 3D en píxeles ordinarios |
| Espacio de trabajo | Un panel guardado que se puede recuperar con un clic |
| Dispersión | Un pincel que dispersa muchas formas a lo largo de un trazo |
| Cuadrícula de pinceles | Las celdas con herramientas en la columna de herramientas |
| Estabilizador | Suavizado: cuanto mayor el número, más suave es la línea y más se retrasa tras el lápiz |
| Capa de corrección | Una capa sin píxeles que recoloriza todo lo que hay debajo (niveles, tono, mapa de degradado, …) |
| Capa de trazos | Una capa donde el lápiz dibuja curvas con nodos en lugar de píxeles |
| Estilo de capa | Borde, sombra, resplandor, superposición de color: se calcula al mostrarse, los píxeles de la capa no cambian |
| Lienzo | El área de trabajo de una imagen; cada imagen tiene su propio lienzo y pestaña |

<a id="chapter-24"></a>

## Diferencias con SAI

Una comparación característica por característica está en [docs/32-sai-comparison.md](32-sai-comparison.md). Los puntos principales:
- la regla de perspectiva es propia (1–3 puntos de fuga, no una capa, sin cuadrícula) y no se guarda;
- Acuarela con “Amplificar densidad” está ajustada a mediciones, no tomada del código de SAI;
- las marcas de carpeta para visibilidad no se guardan en el archivo;
- los filtros más allá de los tres operativos de SAI 2017 son propios, como en Clip Studio Paint.

<a id="chapter-25"></a>

## Solución de problemas

Reporta un error en la página [Issues](https://github.com/grazyping/GrazySAI/issues) (en inglés o ruso):
- qué hiciste;
- qué esperabas y qué sucedió;
- la versión de GrazySAI (en el título de la ventana) y el sistema (Windows o Linux).

Si puedes, adjunta el archivo o una captura de pantalla.

**Autoexamen.** `GrazySAI --self-test report.txt` (en Windows: `Start-Process -Wait .\GrazySAI.exe "--self-test report.txt"` en PowerShell) comprueba sin ventana lo que depende del sistema: las carpetas temporal y de configuración, la escritura y lectura de cada formato (con nombres de archivo no latinos), SQLite para pinceles de CSP, puntas de pincel, fuentes del sistema. El resultado son líneas OK/FAIL en el informe (sin nombre de archivo — `self-test.txt` en la carpeta de configuración); tus archivos no se tocan. Adjunta el informe a un reporte de error.

### Preguntas frecuentes

- **La ventana se dibuja con errores, parpadea o el programa se bloquea al inicio debido al controlador de video.** La configuración permite cambiar el modo de dibujo: “Dibujar con Vulkan / DirectX 12 (requiere reiniciar)”. En Windows, OpenGL es el predeterminado porque Vulkan / DirectX 12 pueden aumentar la latencia del lápiz con algunos controladores; la casilla activa el renderizador alternativo. Permanece activado por defecto en otros sistemas. La imagen se ve igual, solo cambia la forma en que la ventana llega a la pantalla; el lienzo en sí no se vuelve más rápido, pero la vista previa del desenfoque gaussiano y la máscara de nitidez se ejecuta en la tarjeta gráfica (varias veces más rápido a 4K con un radio grande); el resultado de “Aceptar” sigue calculándose por la CPU por lo que no depende de la tarjeta. Si un inicio así falla, el programa vuelve a OpenGL por sí solo. La versión para Windows 7 y 8 no tiene DirectX 12, solo Vulkan si el controlador lo soporta.
- **Sin presión del lápiz.** La barra de estado indica de dónde proviene la presión: “lápiz” o “ratón”. En Windows activa Windows Ink en el controlador de la tableta (o WinTab en la configuración del programa); en Linux la presión se lee directamente.
- **El pincel no pinta nada.** Verifica en orden: la capa no está oculta ni bloqueada; está seleccionada una capa normal (en capas de trazos, formas, texto y 3D no se puede pintar con un pincel — primero “Capa → Rasterizar capa”); no hay ninguna selección en otro lugar (el pincel pinta solo dentro de ella); en una capa con máscara no estás pintando en la máscara; la presión no está por debajo de “Presión mínima” en las opciones.
- **Un panel ha desaparecido.** Quizás se presionó Tab (oculta todos los paneles) — presiona de nuevo. De lo contrario “Ventana → mostrar”; con paneles anclables, “Ventana → Restablecer disposición de paneles”.
- **El programa va lento en un lienzo grande.** Revisa la tarjeta gráfica (el capítulo “Tarjeta gráfica”: las portátiles necesitan la dedicada) y la memoria de historial en “Ayuda → Opciones…”.
- **Un archivo no se abre.** Los formatos legibles se listan en “Archivos y formatos”. Un archivo dañado no bloquea el programa pero muestra un mensaje; adjunta ese archivo a un informe.
