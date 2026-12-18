# Changelog / Cambios

Each release lists its changes in English and in Spanish. The release workflow
copies the section of the version being published into the GitHub release.

Cada versión lista sus cambios en inglés y en español. El flujo de publicación
copia la sección de la versión que se publica a la release de GitHub.

## [Unreleased]

### English

- A Launchpad, chosen under Settings → Search → Search style: a full-screen grid
  of all apps with a search field, Pinned, Recommended, the user and the power
  button, opened from a new dock icon. Hold the left button, or right-click, on
  an app, file or result for its options: open, run as administrator, open its
  location, pin, hide or uninstall it; a held app sinks and springs up.
- With a Launchpad style, Settings → Search can have a tap of the Windows key
  open it instead of Start. Windows shortcuts keep working, and Ctrl+Esc still
  opens Start.
- One Icon style for the Dock and Launchpad, in Settings → Dock:
  each app's own icon, or the same tile for all of them in light, dark, or
  tinted glass in the Windows accent or a colour of your own.
- Launchpad opens over your wallpaper, animated ones such as Wallpaper
  Engine's included, blurred or sharp and dimmed to taste: Settings → Search.
- Programs opened from the Dock or its jump lists, and uninstallers started
  from Launchpad, start in their own folder, as from the Windows taskbar, instead of in timphop's. Programs
  that look for their files where they start now find them, and timphop's
  folder is no longer kept in use by everything it opened.
- Copy diagnostics, in Settings next to Updates: copies the timphop version,
  Windows build, displays and settings, without your location or user name,
  to paste into a bug report. Import settings takes such a report, or a
  config.json, and applies its settings; pinned and recent apps stay, and the
  previous settings are kept in config.json.before-import.
- When Windows blocks location, the Weather settings name the switch to turn on,
  “Let desktop apps access your location” (timphop has no entry of its own
  there), and points to choosing a city instead.
- The menu bar clock shows seconds when Windows shows them in the taskbar
  clock (Settings → Time & language → Date & time, or Taskbar behaviors on
  older Windows 11).

### Español

- Un Launchpad, que se elige en Ajustes → Búsqueda → Estilo de búsqueda: una
  cuadrícula a pantalla completa con todas las aplicaciones, un campo de
  búsqueda, Ancladas, Recomendado, el usuario y el botón de encendido, abierta
  desde un icono nuevo del dock. Mantener pulsado o hacer clic derecho sobre una
  aplicación, archivo o resultado muestra sus opciones: abrir, ejecutar como
  administrador, abrir su ubicación, anclar, ocultar o desinstalar.
- Con un estilo con Launchpad, en Ajustes → Búsqueda se puede hacer que la tecla
  Windows, pulsada sola, lo abra en vez de Inicio. Los atajos de Windows siguen
  funcionando y Ctrl+Esc abre Inicio.
- Un solo Estilo de los iconos para el Dock y Launchpad, en Ajustes →
  Dock: el icono de cada app, o el mismo fondo para todas en claro,
  oscuro o cristal teñido con el color de énfasis de Windows o el que elijas.
- Launchpad se abre sobre tu fondo de pantalla, también los animados como los
  de Wallpaper Engine, difuminado o nítido y atenuado al gusto: Ajustes →
  Búsqueda.

- The menu bar's network icon opens a menu under it, as the Wi-Fi menu does
  on macOS: the network you are connected through and whether it reaches the
  internet, then *Other Networks…* and *Network Settings…*. *Other
  Networks…* shows the Wi-Fi networks in the same menu, in the order of
  Windows' own list: a switch to turn Wi-Fi on or off, the connected network
  with *Disconnect*, the networks in range, and Windows' Wi-Fi settings.
  Clicking a saved or open network joins it; a new secured network opens
  Windows' list to ask for its password. The icon used to open Windows' list
  at the bottom of the screen.

- El icono de red de la barra superior abre un menú bajo él, como el menú
  Wi-Fi de macOS: la red por la que estás conectado y si llega a internet, y
  después *Otras redes…* y *Configuración de red…*. *Otras redes…* muestra
  las redes Wi-Fi en el mismo menú, en el orden de la lista de Windows: un
  interruptor para activar o desactivar el Wi-Fi, la red conectada con
  *Desconectar*, las redes al alcance y la configuración Wi-Fi de Windows.
  Al pulsar una red guardada o abierta se conecta; una red protegida nueva
  abre la lista de Windows para pedir su contraseña. Antes el icono abría la
  lista de Windows al pie de la pantalla.
- Los programas que se abren desde el Dock o sus listas de accesos, y los
  desinstaladores que se inician desde Launchpad, empiezan en su propia carpeta, como desde la barra de tareas de
  Windows, en lugar de en la de timphop. Los programas que buscan sus archivos
  donde empiezan ya los encuentran, y la carpeta de timphop deja de quedar en
  uso por todo lo que abrió.
  
- Copiar diagnóstico, en Ajustes junto a Actualizaciones: copia la versión de
  timphop, la compilación de Windows, las pantallas y los ajustes, sin tu
  ubicación ni tu nombre de usuario, para pegarlos en un reporte de error.
  Importar ajustes toma un reporte así, o un config.json, y aplica sus ajustes;
  las aplicaciones ancladas y recientes se mantienen y los ajustes anteriores
  quedan en config.json.before-import.
- Cuando Windows bloquea la ubicación, los ajustes de Clima nombran el
  interruptor que hay que activar, «Permitir que las aplicaciones de escritorio accedan a tu
  ubicación» (timphop no tiene una entrada propia allí), y sugiere elegir una
  ciudad.
- El reloj de la barra de menús muestra los segundos cuando Windows los
  muestra en el reloj de la barra de tareas (Configuración → Hora e idioma →
  Fecha y hora, o Comportamientos de la barra de tareas en versiones
  anteriores de Windows 11).

## [0.1.38]

### English

- Right-click the menu bar's speaker to choose where the sound goes and which
  microphone records, as the taskbar's sound flyout did: useful when Windows
  does not switch to headphones by itself.
- Click the menu bar's battery to choose Windows' power mode (best power
  efficiency, balanced or best performance), as the taskbar's battery flyout
  did on Windows 10. With a power plan other than Balanced, where Windows
  offers no modes, it opens the battery settings as before.
- Uniform icons, as on macOS: every app, folder and the Trash can sit on the
  same rounded tile as Start, lit from above with a soft shadow, the art
  centered and sized alike (Settings → Dock → Icon style). Art in one color
  becomes a white glyph on a vivid tile of that color; any other art keeps
  its colors on a white tile; icons that are already a square fill their
  tile instead of being framed. Right-click an icon → Icon color to pick
  another color, any color, or no tile for that app. Choosing a color
  redraws that icon alone (#195).
- The weather card in the Dock can be compact: only the temperature and the
  sky, in a shorter card (Settings → Dock → Weather → Compact). A side Dock
  already drew it compact (#198).
- On Windows 10, the menu bar's clock opens the calendar again, as the
  taskbar's clock does, instead of the Action Center (#198).
- Fixed on Windows 10: clicking a folder added with "Add folder to Dock"
  showed nothing in the grid view, because its scroll area used a Windows 11
  clip (#202).

### Español

- Clic derecho en el altavoz de la barra superior para elegir por dónde sale
  el sonido y qué micrófono graba, como en el panel de sonido de la barra de
  tareas: útil cuando Windows no cambia solo a los auriculares.
- Clic en la batería de la barra superior para elegir el modo de energía de
  Windows (máxima eficiencia, equilibrado o máximo rendimiento), como en el
  panel de batería de la barra de tareas de Windows 10. Con un plan de
  energía que no sea Equilibrado, donde Windows no ofrece modos, abre la
  configuración de batería como antes.
- Iconos uniformes, como en macOS: cada app, carpeta y la Papelera pueden ir
  sobre el mismo fondo redondeado que Inicio, iluminado desde arriba y con
  una sombra suave, con el dibujo centrado y del mismo tamaño (Ajustes → Dock
  → Estilo de los iconos). Un dibujo de un solo color pasa a ser un glifo
  blanco sobre un fondo vivo de ese color; cualquier otro conserva sus
  colores sobre un fondo blanco; los iconos que ya son un cuadrado llenan su
  fondo en vez de quedar enmarcados. Clic derecho en un icono → Color del
  icono para elegir otro color, cualquiera, o ningún fondo para esa app.
  Elegir un color redibuja solo ese icono (#195).
- La tarjeta del tiempo en el Dock puede ser compacta: solo la temperatura y
  el cielo, en una tarjeta más corta (Ajustes → Dock → Clima → Compacto). En
  un Dock lateral ya se dibujaba compacta (#198).
- En Windows 10, el reloj de la barra superior vuelve a abrir el calendario,
  como el de la barra de tareas, en vez del Centro de actividades (#198).
- Corregido en Windows 10: al hacer clic en una carpeta añadida con «Añadir
  carpeta al Dock» no aparecía nada en la vista de cuadrícula, porque su zona
  de desplazamiento usaba un recorte de Windows 11 (#202).

## [0.1.37]

### English

- The card player shows a row to switch between sources when more than one
  app is playing.
- The card player has a second row with what the classic player has: the
  music library, the volume (click the speaker to mute), shuffle and repeat
  (off, all, one). The library now opens under the card instead of switching
  to the classic player.
- Refined the card player's library and transport icons with crisp vector
  artwork, improved pixel alignment, and better title placement when a track
  has no artist.
- Right-click the player or AI usage in the island to hide it there, or to
  open the Island page of Settings. Settings can show it again.
- Fixed on Windows 10: the search window's icons (the magnifier, System
  Settings results, web search) were drawn as empty boxes, because it asked
  for Segoe Fluent Icons, which only Windows 11 has (#192).

- New option "Match the window colour" in Settings → Appearance, off by default.
  With the bar always visible and a window maximized on the primary display,
  the bar takes exactly that window's colour, and its text turns dark or
  light to stay readable.
- New option "Island shadow" in Settings → Island, on by default: turn
  it off to remove the shadow under the notch.
- New "Island" section in Settings: the indicator style, island shadow,
  expand on hover and music visualizer moved there from Menu bar.
- The island can be hidden, and placed on the left, in the middle or on the
  right of the bar, as a notch or a bubble.
- AI usage can be separated from the island into its own capsules, on the left,
  in the middle or on the right, together or one per AI. The percentage can be
  drawn classic, as a circle or, with one capsule per AI, as a filling border.
- The space between AIs and between the circle and the percentage can be set by
  hand. Fixed the equalizer running past the island when AI usage is separate.
- New options in Settings → Island: "Player design", classic or a compact card,
  and "Expand as one piece", off by default. With it, opening the panel grows the
  notch as one piece with the top row, each side shows its own content (player or
  AI usage) and the music takes the predominant colour of the cover art.
- AI usage keeps showing the last reading when a quota query is rejected or
  timphop restarts, until that period resets or you sign out.
- An AI indicator only appears while it has a percentage to show; without one
  the island stands alone.
- New option "Claude notices" in Settings → Island, off by default: while you
  are in another application, the bar shows when Claude Code finishes or needs
  your answer, with a button to open it. Turning it on adds timphop's hooks to
  Claude Code's settings (a backup is kept); turning it off removes them.

### Español

- La tarjeta del reproductor muestra una fila para cambiar de fuente cuando
  hay más de una aplicación reproduciendo.
- La tarjeta del reproductor tiene una segunda fila con lo que ya tenía el
  clásico: la biblioteca de música, el volumen (clic en el altavoz para
  silenciar), aleatorio y repetición (desactivada, todo, una). La biblioteca
  ahora se abre bajo la tarjeta en vez de cambiar al reproductor clásico.
- Mejorados los iconos vectoriales de la biblioteca y los controles del
  reproductor, su alineación en pantalla y la posición del título cuando la
  pista no tiene artista.
- Clic derecho sobre el reproductor o el uso de IA de la isla para ocultarlo
  ahí mismo, o para abrir la página Isla de Ajustes. Desde Ajustes se puede
  volver a mostrar.
- Corregido en Windows 10: los iconos de la ventana de búsqueda (la lupa,
  los resultados de Configuración de Windows, la búsqueda web) salían como
  cuadros vacíos, porque pedía Segoe Fluent Icons, que solo trae Windows 11
  (#192).

- Nueva opción «Teñir con el color de la ventana» en Ajustes → Apariencia,
  desactivada por defecto. Con la barra siempre visible y una ventana
  maximizada en la pantalla principal, la barra toma exactamente su color,
  y sus letras se vuelven oscuras o claras para que se lean.
- Nueva opción «Sombra de la isla» en Ajustes → Isla, activada por defecto:
  apágala para quitar la sombra bajo el notch.
- Nuevo apartado «Isla» en Ajustes: el estilo del indicador, la sombra de la
  isla, expandir al pasar el cursor y el visualizador de música pasan allí
  desde Barra superior.
- La isla se puede ocultar y poner a la izquierda, al centro o a la derecha de
  la barra, como muesca o como burbuja.
- El uso de IA se puede separar de la isla en sus propias cápsulas, a la
  izquierda, al centro o a la derecha, todas juntas o una por IA. El porcentaje
  se puede ver clásico, en círculo o, con una cápsula por IA, como un borde que
  se va llenando.
- El espacio entre IAs y entre el círculo y el porcentaje se puede ajustar a
  mano. Corregido el ecualizador que se salía de la isla al separar la IA.
- Nuevas opciones en Ajustes → Isla: «Diseño del reproductor», clásico o una
  tarjeta compacta, y «Expandir en una sola pieza», desactivada por defecto. Con
  ella, al abrir el panel la muesca crece como una sola pieza con la fila de
  arriba, cada lado muestra su propio contenido (reproductor o uso de IA) y la
  música toma el color predominante de la carátula.
- El uso de IA sigue mostrando la última lectura si se rechaza una consulta o
  si timphop se reinicia, hasta que el período se renueve o cierres sesión.
- Cada indicador de IA aparece solo cuando tiene un porcentaje que mostrar;
  sin él, la isla queda sola.
- Nueva opción «Avisos de Claude» en Ajustes → Isla, desactivada por defecto:
  si estás en otra aplicación, la barra muestra cuando Claude Code termina o
  necesita tu respuesta, con un botón para abrirlo. Al activarla agrega los
  avisos de timphop a la configuración de Claude Code (guarda una copia); al
  apagarla los quita.

## [0.1.36]

### English

- Native glass backdrop blur on Windows 10 (version 1903 and later) for the
  dock, menu bar, popups and search window, using Windows' host backdrop
  composition when transparency effects are on and falling back cleanly to
  solid panels when off or under Battery Saver.
- Kept Genie animations stacked below the top menu bar as well as the Dock,
  ignored repeated clicks on a Dock icon while its animation is still in
  flight, and waited for stationary strip handover and flushed drawings before
  releasing the minimize stand-in thumbnail.
- Fixed Genie effect capture on HDR and Automatic Color Management (ACM)
  displays by capturing via DXGI Desktop Duplication with per-monitor SDR white
  level tone mapping and falling back to GDI when unavailable.
  composition when transparency effects are on (#179).
- Manual themes (Transparent, Dark, Light, Liquid Glass) now stay locked to the
  chosen style even when Windows transparency effects are turned off or Battery
  Saver activates; automatic fallback to solid panels now applies only when the
  theme is set to Auto.
- Added Shuffle (2-state) and Repeat (Off / All / One) controls to the menu bar
  media player popup.
- Added a built-in local music player in the menu bar popup with automatic music
  folder discovery, a custom folder picker in Settings → Menu bar, deterministic
  gradient covers when a track has no embedded artwork, and an "Always show
  local music" toggle.
- Added a virtualized local music library drawer with a draggable pill
  scrollbar, live search with full keyboard and mouse text selection
  (`Ctrl+A/C/X/V`, drag-select, double-click, arrow navigation), reliable
  playback and progress for long (>1 hour) audio files, and automatic
  persistence of the last track, playback position, shuffle, and repeat across
  restarts when "Always show local music" is enabled.
- Updated the Music visualizer setting in Settings → Menu bar to display the
  4-bar preview inline beside the toggle with a clearer description.

### Español

- Cristal translúcido nativo en Windows 10 (versión 1903 y posteriores) para el
  dock, la barra superior, los paneles emergentes y la ventana de búsqueda,
  usando la composición de fondo del sistema cuando los efectos de
  transparencia están activos y volviendo a paneles sólidos cuando se
  desactivan o con el ahorro de batería.
- La animación Genie ahora se mantiene por debajo de la barra superior además
  del Dock, ignora clics repetidos en un icono mientras su vuelo sigue en
  curso y espera la entrega de franjas fijas y el vaciado de dibujo antes de
  retirar la miniatura de respaldo al minimizar.
- Se corrigió la captura del efecto Genie en pantallas con HDR y Administración
  automática del color (ACM) usando DXGI Desktop Duplication con mapeo del
  nivel blanco SDR por monitor y respaldo a GDI cuando no está disponible.
  transparencia están activos (#179).
- Los temas elegidos manualmente (Transparente, Oscuro, Claro, Liquid Glass) ya
  no cambian solos al desactivar la transparencia de Windows o activar el
  ahorro de batería; el cambio automático a panel sólido ahora aplica solo en
  modo Automático.
- Se añadieron los controles de Aleatorio (2 estados) y Repetición
  (Desactivado / Todo / Una) al popup del reproductor multimedia en la barra
  superior.
- Se integró un reproductor de música local en la barra superior con detección
  automática de carpetas de música, selector de carpeta en Ajustes → Barra
  superior, portadas degradadas cuando una canción no tiene carátula incrustada
  y la opción «Música local siempre visible».
- Se añadió la biblioteca musical virtualizada con barra de desplazamiento tipo
  píldora arrastrable, buscador con selección completa de texto con ratón y
  teclado (`Ctrl+A/C/X/V`, arrastrar, doble clic y flechas), reproducción y
  progreso fiables para audios largos (>1 hora), y guardado automático de la
  última canción, su progreso, aleatorio y repetición entre reinicios cuando
  «Música local siempre visible» está activo.
- En Ajustes → Barra superior, la vista previa de 4 barras del visualizador de
  música ahora aparece alineada junto al interruptor con una descripción más
  clara.

## [0.1.35]

### English

- Added Korean language support across the Dock, menu bar, weather, search, and
  Settings (#172).
- New option "Click shows the windows" in Settings → Windows (#173). It is on
  by default, so a click on an app with several windows still shows them to
  pick from. Turn it off and the click brings the app forward with the window
  you used last in front, as the macOS Dock does. With the app already in
  front, each click switches to its next window instead of minimizing it.
- Added a macOS icon style option for the menu bar in Settings → Menu bar →
  Icon style, and simplified icon/menu animations to follow Windows' animation
  effects setting.
- Added the music visualizer equalizer bars to the Bubble island style as well
  as Notch.
- Updated the menu bar battery icon colors to match Windows 11: green while
  charging, red when critically low (≤ 6 %, taking priority over energy saver),
  orange on energy saver, and the bar ink otherwise.
- Removed the extra divider line below the "AI usage" header in the usage
  panel.
- Fixed the hidden system tray icons flyout closing prematurely when
  right-clicking a tray icon, and roughly halved its opening delay (with
  instant reveal when Windows animations are off) (#169).
- Detached the watchdog (`--guard`) from the dock's process tree and job object
  so ending timphop from Task Manager still restores the Windows taskbar, and
  flushed cleared layered window styles on restore (#169).
- Prevented internal `timphop.exe` helper dialogs (such as Recycle Bin or file
  operations) from spawning a separate timphop icon in the Dock (#170).

### Español

- Se añadió soporte para el idioma coreano en el Dock, la barra superior, el
  clima, la búsqueda y Ajustes (#172).
- Nueva opción «El clic muestra las ventanas» en Ajustes → Ventanas (#173).
  Viene activada, así que un clic en una app con varias ventanas sigue
  mostrándolas para elegir. Al desactivarla, el clic trae la app al frente con
  la última ventana que usaste delante, como el Dock de macOS. Con la app ya
  delante, cada clic pasa a su siguiente ventana en lugar de minimizarla.
- Se añadió el estilo de icono macOS para la barra superior en Ajustes → Barra
  superior → Estilo de icono, y las animaciones del icono y su menú ahora
  siguen directamente los efectos de animación de Windows.
- El visualizador de música ahora también se muestra en el estilo Burbuja de la
  isla, además del estilo Notch.
- Los colores del icono de batería en la barra superior ahora coinciden con
  Windows 11: verde al cargar, rojo en batería crítica (≤ 6 %, con prioridad
  sobre el ahorro de energía), naranja con ahorro de energía y el color del
  tema en uso normal.
- Se eliminó la línea separadora sobrante debajo del título «Uso de IA» en el
  panel de uso.
- Se corrigió el cierre prematuro del panel de iconos ocultos al hacer clic
  derecho en un icono, y se redujo aproximadamente a la mitad su tiempo de
  apertura (apertura inmediata si las animaciones de Windows están
  desactivadas) (#169).
- El guardián (`--guard`) ahora se lanza desacoplado del árbol de procesos y
  del Job Object del dock para que finalizar timphop desde el Administrador de
  tareas siga restaurando la barra de tareas de Windows, aplicando además
  `SWP_FRAMECHANGED` al limpiar los estilos de ventana (#169).
- Los diálogos auxiliares internos de `timphop.exe` (como la Papelera o cuadros
  de archivos) ya no crean un icono fantasma de timphop en el Dock (#170).

## [0.1.34]

### English

- New installations show window previews on hover only for apps with multiple
  windows by default. Existing saved choices are preserved.
- Replaced the Spectrum wallpaper with an autumn lake landscape.
- The divider after pinned apps is on by default, separating pinned apps from
  running apps that are not pinned.
- A clock in the Dock (#159): the time over a short date, in your regional
  format, beside the weather. It is off by default; turn it on in Settings →
  Dock. Drag the clock or the weather along the Dock to swap them; the order
  is kept. A click opens the calendar, as the menu bar's clock does.
- Control Panel windows such as Date and Time, Region or Mouse are each their
  own app in the Dock and the menu bar (#161), with their name and icon, as on
  the taskbar, instead of one "Windows host process (Rundll32)" for all.
- The menu bar clock now follows your Windows regional format's native
  month/day/weekday order (for example, `12月8日, 周二` in Simplified Chinese
  and `Tue, Dec 8` in US English) instead of a fixed day-before-month order
  (#165).

### Español

- Las instalaciones nuevas muestran por defecto vistas previas al pasar el
  puntero solo en apps con varias ventanas. Se conservan las preferencias guardadas.
- Se reemplazó el fondo Espectro por un paisaje otoñal junto a un lago.
- El separador tras las apps fijadas está activado por defecto y separa las
  apps fijadas de las que están abiertas pero no fijadas.
- Un reloj en el Dock (#159): la hora sobre una fecha corta, en tu formato
  regional, junto al clima. Viene desactivado; actívalo en Ajustes → Dock.
  Arrastra el reloj o el clima por el Dock para intercambiarlos; el orden se
  guarda. Un clic abre el calendario, como el reloj de la barra superior.
- Las ventanas del Panel de control, como Fecha y hora, Región o Mouse, son
  cada una su propia app en el Dock y en la barra superior (#161), con su
  nombre y su icono, como en la barra de tareas, en vez de un solo «Windows
  host process (Rundll32)» para todas.
- El reloj de la barra superior ahora sigue el orden nativo de mes, día y día
  de la semana de tu formato regional de Windows (por ejemplo, `12月8日, 周二`
  en chino simplificado y `Tue, Dec 8` en inglés de EE. UU.) en lugar de un
  orden fijo con el día antes del mes (#165).

## [0.1.33]

### English

- Separators can be added among pinned apps to sort them into sections
  (#152): right-click a pinned app or group → Add Separator After. Drag a
  separator to move it, like an app, and drag it out of the Dock or
  right-click it → Remove from Dock to remove it.
- Releases include an SBOM (CycloneDX) of the packages timphop is built from,
  and the installer can be checked with
  `gh attestation verify timphop-Setup.exe --repo sparshy597-arch/timphop`
  to confirm it was built by timphop's release workflow from the tagged
  commit (#149).
- Settings → Dock → Distance from windows sets the space between the Dock and
  maximized windows (0–32 px, 8 by default). At 0, windows reach the Dock, as
  on macOS.

- timphop has its own search window, opened with Alt+Space or the menu bar's
  search button: apps, Windows settings, files by name and by content, a
  calculator, web and keyword searches, and offline definitions once the
  dictionary is added. It follows the dock's theme and language, and Settings →
  Search configures it. Turn it off there to get Windows Search back. The search
  process gives its memory back a few seconds after its window closes.
- As in Spotlight, the search window completes what is typed with the selected
  result, narrows to apps, documents, folders or settings with chips or Ctrl+1
  to Ctrl+4, and shows quick keys: what to type to reach a result.
- Settings → Search → Search appearance sets the search window's theme (the
  dock's, Windows', light or dark), its glass effect, background opacity and
  corner roundness. Its glass is made like the dock's panels: in the light
  themes a bright, see-through glass like Spotlight's, in the others a darker
  glass that still lets the desktop's colours through; each theme has its own
  tint, and the selected result is highlighted without changing its text.
- The menu bar shows the Windows logo before the active app's name by default.
  Pressing it opens a menu like macOS's Apple menu: about this PC, settings,
  the Microsoft Store, recent apps, Force Quit, Task Manager, sleep, restart,
  shut down, lock and sign out. Whatever can lose unsaved work asks first. It
  works on the menu bar of every display.
- The icon and its menu move as they open and close. Settings → Menu bar can
  switch the Windows logo for a ring or a picture of your own (PNG, ICO, JPG or
  BMP; square, 32 to 1024 pixels, up to 1 MB), turn the menu or the movement
  off, or remove the icon.
- Menu-bar system panels receive the clicked display's origin (#145); new
  supported native flyouts are anchored there, while existing windows keep their
  position. New timphop Settings windows open on the requesting display. Fixed
  early/stale anchoring and hidden-instance selection in the `^` flyout.

- Fixed weather remaining on “Checking weather…” after startup: the glass
  recovery timer shared the weather timer's ID and intercepted its updates.

- Settings → Dock → Apps shown can show running apps from all displays or only
  each Dock's own display (#142). Pins remain available everywhere; minimized
  windows, indicators and activation follow that scope without monitor polling.

- Glass recovery now renews the window's DWM host permission and backdrop on
  theme/power changes, with three bounded startup checks for cold-boot timing
  issues (#136). The selected theme is preserved during Windows' solid fallback.

- The hidden-icons flyout no longer slides up from the bottom of the screen
  before reaching the menu bar's arrow: it stays out of sight while Windows
  opens it and fades in right under the arrow, against the menu bar and on
  the display whose arrow was clicked. It no longer slides down when it
  closes either: it goes at once. The taskbar's "Show hidden icons"
  tooltip no longer shows at the bottom of the screen when it closes, nor its
  first icon's tooltip over the menu bar when it opens.
  The arrow that opens it now points down, toward where it opens (#148).
- Clicking an app with several windows shows them to pick from, as on the
  Windows taskbar, instead of bringing them all to the front. With one window,
  a click still brings it to the front or minimizes it.
- The Genie restore ends on a sharp window: its last frame, which stays up
  while the window repaints, now uses a full-resolution copy instead of the
  half-resolution one the animation flies (#138). The copy is compressed
  without loss, about 0.8 MB for a 1080p window.
- Window moves that arrive while the dock is busy, in bursts when the PC wakes,
  unlocks or changes displays, are no longer dropped. With Apps shown set to
  "From the Dock’s display", a window moved to another display then still
  leaves this dock, and timphop.log gets far fewer "el dock estaba ocupado"
  lines.
- The menu bar's app name is centred on the icon before it; it sat a little
  low.
- Settings → Windows → Window previews on hover chooses which apps open their
  window previews when the pointer rests on their icon: every app (as before),
  only apps with several windows, or never, so that hovering only magnifies
  the icon and names the app, as on macOS (#156). A click on an app with
  several windows still shows them to pick from.
- Settings shows the Start item as the dock draws it: the white Windows logo
  on a blue tile.

### Español

- Se pueden añadir separadores entre las apps fijadas para ordenarlas en
  secciones (#152): clic derecho en una app fijada o un grupo → Añadir
  separador después. Se mueven arrastrándolos, como una app, y se quitan
  sacándolos del Dock o con clic derecho → Quitar del Dock.
- Cada versión incluye un SBOM (CycloneDX) de los paquetes con los que se
  compila timphop, y el instalador se puede comprobar con
  `gh attestation verify timphop-Setup.exe --repo sparshy597-arch/timphop`
  para confirmar que lo compiló el flujo de publicación de timphop desde el
  commit de la etiqueta (#149).
- Configuración → Dock → Distancia a las ventanas ajusta el espacio entre el Dock
  y las ventanas maximizadas (0–32 px, 8 por defecto). En 0, las ventanas llegan
  hasta el Dock, como en macOS.

- timphop tiene su propia ventana de búsqueda, que se abre con Alt+Espacio o con
  el botón de búsqueda de la barra superior: aplicaciones, configuración de
  Windows, archivos por nombre y por contenido, calculadora, búsquedas web y por
  palabra clave, y definiciones sin conexión una vez añadido el diccionario.
  Sigue el tema y el idioma del dock, y se configura en Ajustes → Búsqueda;
  desactivarla devuelve la búsqueda de Windows. El proceso de búsqueda devuelve
  su memoria unos segundos después de cerrarse la ventana. Su cristal es como
  el de los paneles del dock: claro y translúcido como Spotlight en los temas
  claros, más oscuro pero dejando ver los colores del escritorio en los demás;
  cada tema tiene su tinte, y el resultado seleccionado se resalta sin cambiar
  su texto.
- La barra superior muestra por defecto el logotipo de Windows antes del nombre
  de la aplicación activa. Al pulsarlo se abre un menú como el menú Apple de
  macOS: acerca de este PC, configuración, Microsoft Store, aplicaciones
  recientes, forzar salida, Administrador de tareas, suspender, reiniciar,
  apagar, bloquear y cerrar sesión. Lo que puede perder trabajo sin guardar
  pregunta antes. Funciona en la barra superior de cada pantalla.
- El icono y su menú se mueven al abrirse y cerrarse. En Ajustes → Barra
  superior se puede cambiar el logotipo de Windows por un anillo o por una
  imagen propia (PNG, ICO, JPG o BMP; cuadrada, de 32 a 1024 píxeles, de hasta
  1 MB), desactivar el menú o el movimiento, o quitar el icono.
- Los paneles del sistema reciben la pantalla del clic en la barra superior
  (#145); los paneles nativos nuevos compatibles se colocan allí y las ventanas
  existentes conservan su posición. Ajustes de timphop se abre en la pantalla de
  origen. Corregidos el anclaje anticipado y la selección de paneles ocultos de `^`.

- Corregido el clima atascado en «Consultando clima…» tras arrancar: el
  temporizador del cristal compartía el identificador del clima e interceptaba sus avisos.

- Ajustes → Dock → Apps que se muestran permite mostrar las apps de todas las pantallas
  o solo las de cada Dock (#142). Los anclajes siguen disponibles; las ventanas
  minimizadas, los indicadores y la activación respetan el filtro sin sondeo.

- La recuperación del cristal renueva el permiso de la ventana en DWM y el fondo
  al cambiar tema o energía, con tres comprobaciones acotadas al arrancar (#136).
  El tema elegido se conserva durante el modo opaco temporal de Windows.

- El panel de iconos ocultos ya no sube desde el pie de la pantalla antes de
  llegar a la flecha de la barra superior: queda oculto mientras Windows lo
  abre y aparece con un fundido justo bajo la flecha, pegado a la barra
  superior y en la pantalla cuya flecha se pulsó. Tampoco baja deslizándose
  al cerrarse: desaparece al instante. La ayuda "Mostrar iconos
  ocultos" de la barra de tareas ya no aparece al pie de la pantalla al
  cerrarlo, ni la de su primer icono sobre la barra superior al abrirlo.
  La flecha que lo abre ahora apunta hacia abajo, hacia donde se abre (#148).
- Al hacer clic en una app con varias ventanas se muestran para elegir una,
  como en la barra de tareas de Windows, en lugar de traerlas todas al frente.
  Con una sola ventana, el clic la sigue trayendo al frente o minimizándola.
- La restauración con efecto genio termina con la ventana nítida: su último
  fotograma, que se mantiene mientras la ventana se vuelve a dibujar, usa una
  copia a resolución completa en lugar de la de media resolución con la que
  vuela la animación (#138). La copia se guarda comprimida sin pérdida, unos
  0,8 MB para una ventana de 1080p.
- Los movimientos de ventanas que llegan mientras el dock está ocupado, en
  ráfagas al reanudar, desbloquear o cambiar de pantallas, ya no se descartan.
  Con Apps que se muestran en "De la pantalla del Dock", una ventana movida a
  otra pantalla sale de este dock, y timphop.log tiene muchas menos líneas "el
  dock estaba ocupado".
- El nombre de la aplicación en la barra superior queda centrado con el icono
  que lo precede; estaba un poco más bajo.
- Ajustes → Ventanas → Vistas previas al pasar el puntero elige qué apps abren
  las vistas previas de sus ventanas cuando el puntero se detiene en su icono:
  todas (como hasta ahora), solo las que tienen varias ventanas, o ninguna, de
  modo que pasar el puntero solo amplía el icono y muestra el nombre de la app,
  como en macOS (#156). Un clic en una app con varias ventanas sigue
  mostrándolas para elegir.
- Ajustes muestra el elemento Inicio como lo dibuja el dock: el logotipo
  blanco de Windows sobre un cuadro azul.

## [0.1.32]

### English

- The optional menu bar music visualizer now follows real output levels
  instead of a repeating animation. One shared reader samples at most 20
  times per second and stops when paused, hidden, muted or Windows animations
  are disabled. It reads output levels without capturing audio samples.

- The music notch adjusts its width to the track title, and the optional
  visualizer adds four animated bars beside it.

- New Settings → Dock → *Follow the focused window*, off by default. With
  multiple displays, the menu bar appears only on the display of the window
  you are using. A Dock that hides automatically or intelligently moves there;
  an always-visible Dock stays put.

- The Dock can optionally appear on every display, with independent hover and
  full-screen behavior on each one.

- Folders opened from the Dock now use the default file manager configured in
  Windows. If a replacement is installed, the File Explorer pin opens This PC
  with it; otherwise, behavior stays the same. “Show in folder” still uses
  File Explorer.

- The hidden-icons flyout stays under the menu bar's arrow when its icons
  change while it is open. Quitting an app from its tray menu took the flyout
  to the bottom of the screen, where the taskbar would be.
- New Settings → Dock → *Follow the focused window*, off by default: with more
  than one display, the menu bar shows only on the display of the window you
  are working in, and a Dock that hides automatically or intelligently moves
  there. The other displays give the menu bar's strip to their windows, which
  maximize to the full height. An always-visible Dock stays put, so its own
  reserved space does not move at every switch.
- New Settings → Dock → *Divider after pinned apps*, off by default: a
  divider sets running apps that are not pinned apart from pinned ones.

### Español

- El visualizador de música opcional sigue el nivel real de salida, en lugar
  de una animación repetitiva. Un único lector consulta como máximo 20 veces/s
  y se detiene en pausa, oculto, silenciado o sin animaciones de Windows. Lee
  la mezcla de la salida predeterminada, sin capturar muestras de audio.
- El panel de iconos ocultos se queda bajo la flecha de la barra superior
  aunque cambien sus iconos con él abierto. Al salir de una app desde su menú
  de bandeja, el panel bajaba al pie de la pantalla, donde iría la barra de
  tareas.
- Nuevo Ajustes → Dock → *Seguir a la ventana activa*, desactivado por
  defecto: con más de una pantalla, la barra superior solo aparece en la de la
  ventana en la que trabajas, y un Dock que se oculta de forma automática o
  inteligente se mueve allí. Las demás pantallas ceden la franja de la barra
  a sus ventanas, que se maximizan a toda la altura. Un Dock siempre visible
  se queda donde está, para no mover su espacio reservado en cada cambio.
- Nuevo Ajustes → Dock → *Separador tras las apps fijadas*, desactivado por
  defecto: un separador aparta las apps abiertas que no están fijadas de las
  fijadas.

## [0.1.31]

### English

- A hidden Dock now comes out while an app asks for attention (a new message,
  for example), so its bounce and badge can be seen, and hides again when the
  bounce ends (#120). Not over full-screen apps or during Alt+Tab.

- The menu bar no longer scans every running process on the UI thread each
  time it refreshes to find which AI clients are open: a worker does it, at
  most every 3 seconds. Each scan took 8-23 ms and ran several times per window
  event, and minimizing a window no longer redraws the menu bar (#120).

- Moving the Dock to a display with another scale no longer logs "the dock was
  busy" lines: those were Windows reporting the Dock's own move, which already
  handles the new display. The weather popup now closes with that move (#120).

- The genie no longer jumps when it starts: the stand-in of a minimizing window
  now sits exactly where the window was, without its invisible borders. A
  maximized window (File Explorer most of all) showed it a few pixels off and
  larger for a frame. Opening it again,
  the last frame of the genie now stays until the window has painted, instead
  of showing it blank for a frame (#120).

- Right-clicking a menu bar tray icon now hands the app the temporary foreground
  permission needed to open its menu (#122). Electron apps could receive the
  callback successfully but refuse to show the menu. The real-input regression
  checks an actual menu in a separate process, not just delivery of the callback.

- Wallpaper previews fill four independent masonry columns, avoiding repeated
  aligned rows without adding resize observers or background work.
- Accessory battery now reads the Compx 2.4 GHz receiver of the Redragon M916
  PRO 1K mouse (3554:F5D5), using read-only link and battery queries.

### Español

- El Dock oculto sale mientras una app pide atención (un mensaje nuevo, por
  ejemplo), para que se vean su rebote y su insignia, y vuelve a ocultarse al
  terminar el rebote (#120). No sale sobre apps a pantalla completa ni durante
  Alt+Tab.

- La barra superior ya no recorre todos los procesos en el hilo de la interfaz
  en cada actualización para saber qué clientes de IA están abiertos: lo hace un
  hilo aparte, como mucho cada 3 segundos. Cada recorrido tardaba 8-23 ms y se
  repetía varias veces por evento de ventana. Además, minimizar una ventana ya
  no redibuja la barra superior (#120).

- Llevar el Dock a una pantalla con otra escala ya no escribe líneas de «el dock
  estaba ocupado» en el registro: eran avisos de Windows por el propio
  movimiento del Dock, que ya atiende la pantalla nueva. El popup del clima se
  cierra con ese movimiento (#120).

- El efecto genio ya no da un salto al empezar: la copia de la ventana que se
  minimiza queda exactamente donde estaba, sin sus bordes invisibles. Con una
  ventana maximizada (sobre todo el Explorador de archivos) aparecía unos
  píxeles desplazada y más grande durante un fotograma. Al volver a abrirla, el
  último fotograma del genio espera
  a que la ventana se pinte, en vez de dejarla ver en blanco un instante (#120).

- El clic derecho en un icono de la bandeja cede a la app el permiso temporal
  para abrir su menú (#122). Las apps Electron podían recibir el aviso sin
  mostrarlo. La prueba con un clic real comprueba que se abre un menú en otro
  proceso, además de comprobar que llega el aviso.

- Los fondos se reparten en cuatro columnas masonry independientes, evitando
  filas repetidas sin añadir observadores de tamaño ni trabajo en segundo plano.
- La batería de accesorios ahora lee el receptor Compx 2.4 GHz del ratón
  Redragon M916 PRO 1K (3554:F5D5), con consultas de solo lectura de enlace y batería.

## [0.1.30]

### English

- The empty Dock context menu can now open Windows Settings, alongside Task
  Manager and Taskbar settings.

- All seven pet previews in Settings now walk, blink, hop, lift weights and change expression,
  with a different routine for each character. They use the Dock's own artwork,
  including its hand-aligned lifting rig, pause outside the visible area and respect reduced motion.

- Fixed timphop closing by itself every few minutes or hours with a heap
  corruption error (0xC0000374, issue #114). Every crash happened inside
  Windows' UI Automation, while it delivered a property change of a taskbar
  icon to timphop. timphop no longer subscribes to those changes: the menu bar's
  tray icons still follow icons being added, removed, hidden or changed,
  through the taskbar's structure changes and Windows' icon settings.

- The menu bar shows an airplane instead of the no-internet icon while airplane
  mode is on (issue #111). It follows Windows automatically, on Windows 10 and
  11: Windows reports the change, nothing is polled. Turning Wi-Fi back on in
  airplane mode shows the Wi-Fi connection, as Windows does.

- Pointer handoff between the Dock and menu bar releases leftover Dock capture
  when no press or drag is active (#109). Primary and secondary bar clicks no
  longer implicitly activate their persistent windows. Active gestures and the
  music popup's explicit keyboard focus keep their existing behavior.

- Dropping drive roots or folders ending in a backslash onto an app preserves
  separate file arguments (issue #106). Browser profiles and recent items share
  Windows argument escaping; Show in Explorer uses the native selection API.

- Settings can save again when `config.json` became unreadable (issue #98).
  An empty, zero-filled or otherwise broken file made every save fail, so no
  setting could change. The broken file is now kept as `config.json.corrupt`
  and the save starts from the defaults. A byte order mark (added by older
  Notepad and PowerShell 5.1) no longer makes a valid file unreadable, and
  saves reach the disk before replacing the file, so a power cut cannot leave
  it empty. The error details no longer mix Spanish into other languages: they
  are in English, like the Windows messages they include.

- Windows 10 shows the laptop battery percentage in the menu bar automatically
  (issue #112). Windows 11 keeps following its native percentage preference.
  No new Settings switch or battery polling is added.

- Dock icons show the progress bars apps put on their taskbar button: a
  download in a browser, a copy in Explorer, an installer. The bar runs along
  the bottom of the icon, green while working, yellow when paused and red on
  an error; a bar with no known amount pulses. As with overlay icons, an app
  that was already running when the Dock started shows its bar after it is
  restarted.

- Claude's usage now shows with only Claude Desktop signed in (issue #101).
  Current Desktop versions write their log to `%LOCALAPPDATA%\Claude\logs`,
  outside their data folder, so the reader never found the account and showed
  `—`. Claude Code and Desktop remain one Claude indicator: Code's reading
  first, Desktop's recent local reading otherwise.

- Hovering a window's preview briefly shows a live, full-size stand-in at its
  screen position, including minimized windows. Leaving the card, Escape or a
  selection removes it. DWM maintains the content; the original window keeps
  its focus, placement and minimized state, with no capture loop or extra timer.

- Next and Previous on a YouTube or browser video keep the music popup open.
  The browser drops its media session for a second or two while the next
  video loads; the menu bar now keeps showing the last track for up to
  4 seconds instead of closing the popup and emptying the bar.

- Appearance's wallpaper gallery offers an opt-in automatic rotation switch
  and a 1–10 minute interval selector. Windows schedules changes even with timphop closed,
  using verified originals downloaded once. Disabling keeps the visible image;
  selecting a still image stops rotation. No background polling is added.
  Preparation now reports verified-image progress; retry resumes the failed
  operation from cache. Preview-read failures no longer misreport activation,
  and Windows state verification tolerates a brief transition. New timing
  defaults to 4 minutes; existing Windows preferences are preserved.

- A Dock that stays frozen is now replaced: after about 20 seconds the
  Windows taskbar comes back as before, and after about a minute the frozen
  Dock is closed and a new one starts. A frozen Dock kept its windows on top
  and its mouse hook, which could make the mouse lag. A replacement that
  freezes again within 10 minutes is closed without restarting, and a Dock
  paused in a debugger is never closed.

- Clicks or animation ends discarded while the Dock was busy are now written
  to timphop.log with a running count, instead of only to a console a release
  build doesn't have.

- Russian now works everywhere: choosing Русский in Settings no longer falls
  back to the Windows language, and the Dock, menu bar and weather are
  translated. Windows set to Russian selects it automatically. A test now
  checks that every language Settings offers is known to the Dock.

- AI usage no longer stops refreshing for good if its helper process hangs:
  the helper is stopped after 60 seconds and the next refresh runs as usual.

- At startup the Dock checks whether each pinned app still exists once
  instead of twice.

- Settings writes errors it recovers from quietly to timphop.log, so bug
  reports include them.

- The code-signing guide referenced by the release and WinGet workflows is
  now in the repository as CODE-SIGNING.md.

- Alt+Tab hides and pauses the persistent mascot, then resumes the same pose,
  animations and remaining action time. Menu-bar layout changes preserve its
  position wherever it fits; otherwise its path is constrained to the free
  space. With no room it waits hidden, without polling or a running action timer.

### Español

- El menú contextual del espacio vacío del Dock ahora puede abrir Ajustes de
  Windows, además del Administrador de tareas y la configuración de la barra
  de tareas.

- Las siete mascotas de Ajustes ahora caminan, parpadean, saltan, levantan pesas y cambian de
  expresión, cada una con su propia rutina. Usan los dibujos del Dock, se pausan
  fuera del área visible y respetan la opción de reducir movimiento. Las pesas
  usan la misma animación del Dock, con las manos alineadas sobre la barra.

- Se corrigió que timphop se cerrara solo cada pocos minutos u horas con un
  error de corrupción del heap (0xC0000374, issue #114). Todos los cierres
  ocurrían dentro de UI Automation de Windows, mientras entregaba a timphop un
  cambio de propiedad de un icono de la barra de tareas. timphop ya no se
  suscribe a esos cambios: los iconos de la bandeja en la barra superior
  siguen reflejando los que se añaden, quitan, ocultan o cambian, a través de
  los cambios de estructura de la barra de tareas y de los ajustes de iconos
  de Windows.

- La barra superior muestra un avión en lugar del icono de sin internet mientras
  el modo avión está activado (issue #111). Sigue a Windows automáticamente, en
  Windows 10 y 11: Windows avisa del cambio, no se consulta periódicamente. Si
  se vuelve a encender el Wi-Fi en modo avión, se muestra la conexión Wi-Fi,
  como hace Windows.

- Al pasar del Dock a la barra superior, se libera una captura pendiente si ya
  no hay pulsación ni arrastre activo (#109). Los clics en la barra principal y
  sus copias no activan sus ventanas persistentes. Se conservan los gestos
  activos y el foco de teclado que solicita el popup de música.

- Arrastrar raíces de unidades o carpetas terminadas en barra invertida a una
  app conserva los argumentos separados (issue #106). Los perfiles y elementos
  recientes comparten el escape; Mostrar en el Explorador usa la API nativa.

- Ajustes vuelve a poder guardar cuando `config.json` quedó ilegible (issue
  #98). Un archivo vacío, lleno de ceros o dañado hacía fallar todos los
  guardados, así que ningún ajuste se podía cambiar. Ahora el archivo dañado
  se conserva como `config.json.corrupt` y el guardado parte de los valores
  por defecto. Una marca BOM (la añaden el Bloc de notas antiguo y PowerShell
  5.1) ya no impide leer un archivo válido, y cada guardado llega al disco
  antes de reemplazar el archivo, así que un apagón no puede dejarlo vacío.
  Los detalles del error ya no mezclan español con otros idiomas: están en
  inglés, como los mensajes de Windows que incluyen.

- Windows 10 muestra automáticamente el porcentaje de batería del portátil
  en la barra superior (issue #112). Windows 11 conserva su preferencia nativa.
  No se añaden interruptores ni consultas periódicas de batería.

- Los iconos del Dock muestran las barras de progreso que las apps ponen en
  su botón de la barra de tareas: una descarga en el navegador, una copia en
  el Explorador, un instalador. La barra recorre la parte baja del icono,
  verde mientras avanza, amarilla en pausa y roja ante un error; una barra
  sin cantidad conocida late. Como con los iconos superpuestos, una app que
  ya estaba abierta cuando arrancó el Dock muestra su barra al reiniciarla.

- El uso de Claude ya se muestra con solo Claude Desktop (issue #101). Las
  versiones actuales de Desktop escriben su registro en
  `%LOCALAPPDATA%\Claude\logs`, fuera de su carpeta de datos, y el lector no
  encontraba la cuenta y mostraba `—`. Claude Code y Desktop siguen siendo un
  solo indicador de Claude: primero la lectura de Code y, si no hay, la lectura
  local reciente de Desktop.

- Al pasar por una miniatura se muestra brevemente la ventana a tamaño real,
  también si está minimizada. Salir, pulsar Escape o seleccionar la retira.
  DWM mantiene el contenido; la ventana original conserva su foco, posición
  y estado, sin capturas periódicas ni temporizadores adicionales.

- Siguiente y Anterior en un vídeo de YouTube o del navegador ya no cierran
  la ventana de música. El navegador cierra su sesión multimedia uno o dos
  segundos mientras carga el siguiente vídeo; la barra superior ahora sigue
  mostrando la última canción hasta 4 segundos en vez de cerrar la ventana y
  vaciarse.

- La galería de Apariencia incluye cambio automático opcional cada 1–10 minutos.
  Windows alterna los originales verificados descargados una vez, incluso con
  timphop cerrado. Apagarlo conserva la imagen visible; elegir un fondo fijo
  detiene la rotación. No se añaden consultas periódicas.
  La preparación muestra el progreso de imágenes verificadas y Reintentar
  reanuda la operación desde la caché. Un fallo al leer la previsualización ya
  no se confunde con un fallo de activación; la comprobación de Windows admite
  una transición breve. El intervalo predeterminado es de 4 minutos; se conserva
  el intervalo que el usuario ya haya elegido en Windows.

- Un Dock que se queda congelado ahora se reemplaza: a los 20 segundos vuelve
  la barra de tareas de Windows, como antes, y al minuto se cierra el Dock
  congelado y se inicia uno nuevo. Un Dock congelado mantenía sus ventanas
  encima y su gancho del ratón, que podía ralentizar el puntero. Un reemplazo
  que se congela otra vez antes de 10 minutos se cierra sin reiniciarse, y un
  Dock detenido en un depurador nunca se cierra.

- Los clics o finales de animación descartados mientras el Dock estaba ocupado
  se anotan en timphop.log con un recuento, no solo en una consola que la
  versión publicada no tiene.

- El ruso funciona en todas partes: elegir Русский en Ajustes ya no vuelve al
  idioma de Windows, y el Dock, la barra superior y el tiempo están
  traducidos. Con Windows en ruso se elige automáticamente. Una prueba
  comprueba que el Dock conoce cada idioma que ofrece Ajustes.

- El uso de IA ya no deja de actualizarse para siempre si su proceso auxiliar
  se cuelga: se detiene a los 60 segundos y la siguiente actualización sigue.

- Al iniciar, el Dock comprueba una sola vez, no dos, si cada app anclada
  sigue instalada.

- Ajustes anota en timphop.log los errores de los que se recupera sin avisar,
  para que los informes de errores los incluyan.

- La guía de firma de código que citan los flujos de publicación y WinGet
  está ahora en el repositorio como CODE-SIGNING.md.

- Alt+Tab oculta y pausa la mascota permanente; después retoma la misma pose,
  animaciones y tiempo restante. Los cambios de espacio de la barra conservan
  su posición siempre que quepa y limitan el recorrido cuando sea necesario.
  Sin espacio espera oculta, sin sondeos ni temporizador de acciones activo.

## [0.1.29]

### English

- AI usage no longer draws an empty quota ring when no quota is available.
  Claude can fall back to Desktop's local quota history when the account and
  organization match and the observation is at most 20 minutes old. Both sources
  appear as Claude with the available session and weekly limits. No Desktop
  credentials are decrypted, no extra requests are sent, and reset times are
  never guessed.

- Fixed the Dock sometimes crashing at sign-in and never appearing, leaving
  the Windows taskbar. Worker threads leaving COM's multithreaded apartment
  could make Windows unload dcomp.dll while the Dock's compositor was still
  being created on another thread. The apartment now stays alive for the
  whole process, as Microsoft recommends.

- Faster start at sign-in: the Dock no longer waits for its watchdog to launch
  (antivirus held that launch 1.6 s on the critical path), and the menu bar
  starts after the Dock's first frame, since it waits on Explorer for 2-5 s
  while Windows signs in. The Windows taskbar is still hidden only once the
  watchdog is watching. Windows' own input, Start and Search hosts no longer
  count as a full-screen app; their empty screen-sized window hid the Dock for
  12 s after sign-in. The log now notes how long Windows took to run timphop
  and which program was in front when the Dock hid.

- Weather temperatures can be displayed in Celsius or Fahrenheit from
  Settings → Dock → Weather. The choice applies to the card, popup, hourly/daily
  forecasts and feels-like values with either provider. Switching units reuses
  cached data and preserves the selected forecast without another request.

- Activating or launching an app from the Dock dismisses an active Windows
  shell panel first, so Quick Settings no longer keeps focus over the app.
  The wait for panel dismissal stays off the Dock's activation thread.

- Settings retries brief Windows file-replacement blocks and keeps the previous
  config intact on persistent failures. The save warning offers error details
  and a retry action. Dock sliders publish the latest choice during a drag,
  without reconfiguring the menu bar for each size or spacing step (#98).

- Graphics initialization keeps Direct3D/Direct2D thread protection when sharing
  devices with Windows Composition. Startup phase/error diagnostics and watchdog
  exit codes help investigate native crashes; release PDBs are archived separately
  from the installer. This hardens startup without claiming a confirmed cause for
  the intermittent access violation reported in #100.

- Santa's cap has a connected folded tip and pompom, shared by the Dock and
  Settings preview. Every Dock mascot can do three weightlifting repetitions
  with coordinated arms, grounded feet and all-white weights.
  Shoulder anchors, grips and lift heights fit each character; the bar stays
  below faces and beards, without duplicated hands or plates below the feet.
  Menu-bar visits include the same exercise, sized to the bar with room for plates.
  The compositor runs the animation; interruptions and reduced motion clear it.

- Alt+Tab keeps the weather tile visible with the Dock instead of leaving an
  empty slot. Forecast demand pauses during switching, and queued weather input
  cannot take over the switcher's hover or open another panel over it. Closing
  the switcher resumes refreshes even when no selected app redraws the Dock.

- Window previews stay open when crossing a neighboring Dock icon and update
  in place when sessions open or close. Card changes cancel stale clicks so a
  different terminal or PuTTY session cannot be selected or closed by mistake.

- Santa joins the pixel-art mascots with a red cap and suit, ivory beard,
  waving hand and gold buckle. It shares all event actions and companion walks,
  and is enabled/selected by default for new configurations. Existing character
  and visibility choices are preserved; Settings previews match the Dock sprite.

- Weather automatically falls back to MET Norway during temporary Open-Meteo
  failures, with independent provider cooldowns, a bounded persistent cache and
  conditional requests. No API key, parallel requests or extra background timer.
  Manual city lookups retain their time zone; unavailable backup fields remain
  absent instead of being estimated. Weather source credits and privacy are updated.

### Español

- Uso de IA ya no dibuja un anillo de cuota vacío cuando no hay datos.
  Claude puede usar como respaldo el historial local de Desktop si coinciden
  cuenta y organización y la muestra no supera los 20 minutos. Ambas fuentes
  aparecen como Claude con sus límites de sesión y semana. No se descifran
  credenciales de Desktop, no se añaden peticiones ni se inventan horas de reinicio.

- Corregido el Dock que a veces fallaba al iniciar sesión y no llegaba a
  aparecer, dejando la barra de Windows. Los hilos auxiliares que salían del
  apartamento COM multihilo podían hacer que Windows descargara dcomp.dll
  mientras el compositor del Dock se creaba en otro hilo. Ahora ese
  apartamento se mantiene vivo todo el proceso, como recomienda Microsoft.

- Arranque más rápido al iniciar sesión: el Dock ya no espera a que se lance
  su proceso guardián (el antivirus retenía ese lanzamiento 1,6 s en el camino
  crítico), y la barra superior arranca tras el primer fotograma del Dock,
  porque espera a Explorer 2-5 s mientras Windows inicia la sesión. La barra
  de Windows sigue ocultándose solo cuando el guardián ya vigila. Los procesos
  de Windows de entrada de texto, Inicio y Búsqueda ya no cuentan como app a
  pantalla completa; su ventana vacía del tamaño de la pantalla ocultaba el
  Dock 12 s tras iniciar sesión. El registro anota ahora cuánto tardó Windows
  en ejecutar timphop y qué programa estaba al frente cuando el Dock se ocultó.

- El clima permite elegir Celsius o Fahrenheit en Ajustes → Dock → Clima.
  La unidad se aplica a la tarjeta, popup, horas, días y sensación térmica con
  ambos proveedores. Cambiarla reutiliza la caché y conserva la selección del
  pronóstico sin realizar otra consulta.

- Al activar o abrir una app desde el Dock, primero se cierra el panel activo
  del shell de Windows, para que Ajustes rápidos no retenga el foco sobre la app.
  La espera de cierre no bloquea el hilo de activación del Dock.

- Ajustes reintenta bloqueos breves de Windows al reemplazar la configuración
  y conserva el archivo anterior si el error persiste. El aviso permite ver la
  causa y reintentar. Los deslizadores aplican el último valor durante el arrastre,
  sin reconfigurar la barra superior en cada cambio de tamaño o separación (#98).

- La inicialización gráfica conserva la protección entre hilos de Direct3D y
  Direct2D al compartir dispositivos con el compositor. Nuevas trazas de inicio,
  códigos de salida y símbolos PDB separados del instalador facilitan investigar
  cierres nativos. Se refuerza el arranque sin atribuir todavía una causa confirmada
  a la violación de acceso intermitente de #100.

- El gorro de Papá Noel une el pliegue con el pompón en el Dock y en Ajustes.
  Todas las mascotas pueden hacer tres levantamientos, con brazos coordinados,
  pies apoyados y pesas completamente blancas. La animación usa el compositor
  y se detiene al interrumpirse o desactivar las animaciones.
  Los hombros, agarres y alturas se ajustan a cada personaje: la barra queda bajo
  la cara y la barba, sin manos duplicadas ni discos por debajo de los pies.
  Las visitas a la barra superior incluyen el ejercicio, adaptado a su tamaño
  y con espacio para los discos.

- Alt+Tab conserva la tarjeta del clima junto al Dock, sin dejar un hueco vacío.
  Pausa las consultas durante el cambio y evita que eventos pendientes del clima
  alteren la selección o abran otro panel sobre el selector de ventanas. Al salir,
  reanuda las actualizaciones aunque ninguna selección redibuje el Dock.

- Las previsualizaciones siguen abiertas al cruzar un icono vecino del Dock y
  se actualizan al abrir o cerrar sesiones. Los cambios de tarjetas cancelan
  clics pendientes para evitar seleccionar o cerrar otra sesión por error.

- Papá Noel se incorpora a las mascotas pixel art con gorro y traje rojo, barba
  blanca, mano que saluda y hebilla dorada. Comparte los eventos y paseos de las
  demás mascotas y queda activo/seleccionado por defecto en configuraciones nuevas.
  Conserva las elecciones guardadas; la preview de Ajustes usa el dibujo del Dock.

- El clima usa MET Norway como respaldo ante fallos temporales de Open-Meteo,
  con pausas por proveedor, caché persistente acotada y consultas condicionales.
  Sin API key, peticiones paralelas ni temporizadores adicionales. Las ciudades
  elegidas conservan su zona horaria; los campos ausentes del respaldo no se
  inventan. Se actualizan los créditos y la política de privacidad.

## [0.1.28]

### English

- The media panel follows the player that most recently starts playback. Paused
  apps do not take over, and header arrows select another player without changing
  playback. Transport and seeking stay scoped to the displayed session.

- Custom popups use Windows' native blurred backdrop with a single translucent
  tint, without an additional luminosity effect that makes them appear opaque.
  Weather, media, AI usage, volume, context menus, groups and window previews share
  the material; Frosted, Clear and Liquid Glass retain their differences and the
  owner's light/dark palette. No extra shaders, captures or timers; disabled
  transparency and energy saver keep the solid fallback.

- Dock preferences add a 0–32 px screen-edge distance (8 px by default),
  a fixed-display selector and a 24 px minimum icon size. Automatic display
  behavior remains the default. A disconnected chosen display temporarily uses
  the primary one without forgetting the preference; reconnects follow Windows
  display events. Gap-aware input and hiding keep the edge-to-Dock path usable.

- Enabled-by-default weather completes location setup from foreground Settings.
  An unconfigured Dock card opens its location controls directly, including when
  Settings is already open. Initial focus failures retry on real focus, never
  after denied consent. No weather requests or network watcher before a location
  is available; existing disabled preferences and manual cities are preserved.

- Settings previews use the current Windows wallpaper, including its local cached
  image when the original file was removed. Returning to Settings refreshes the
  preview without polling, and pending reads cannot undo a newly selected wallpaper.
- The website changelog handles Windows line endings and keeps prepared release
  notes hidden until GitHub confirms publication.

### Español

- El panel multimedia sigue al reproductor que empieza a sonar más recientemente.
  Las apps pausadas no lo reemplazan; las flechas de la cabecera permiten elegir
  otro sin cambiar la reproducción. Los controles actúan solo sobre el mostrado.

- Los popups usan el fondo desenfocado nativo de Windows con un único tinte
  translúcido, sin el efecto adicional de luminosidad que los hacía parecer opacos.
  Clima, multimedia, IA, volumen, menús, grupos y previews comparten el material;
  Esmerilado, Transparente y Liquid Glass conservan sus diferencias y la paleta de
  su superficie de origen. Sin shaders, capturas ni temporizadores adicionales;
  sin transparencia o con ahorro de energía se mantiene la alternativa sólida.

- Ajustes del Dock incorpora distancia al borde de 0–32 px (8 px por defecto),
  elección de pantalla fija y tamaño mínimo de iconos de 24 px. Conserva la
  pantalla automática por defecto; si la elegida se desconecta, usa la principal
  sin olvidar la preferencia. Responde a eventos de Windows al reconectarla y
  mantiene el recorrido de hover y ocultación al cambiar la distancia al borde.

- El clima activo por defecto completa su ubicación desde Ajustes en primer plano.
  La tarjeta sin configurar abre directamente ese apartado, incluso con Ajustes
  ya abierto. Recupera fallos iniciales de foco al activarse la ventana, sin repetir
  permisos denegados. Sin consultas ni observador de red hasta tener ubicación;
  conserva las preferencias desactivadas y las ciudades manuales.

- Las previews de Ajustes usan el fondo actual de Windows, incluida su copia local
  cuando el original fue eliminado. Al volver a Ajustes se actualizan sin sondeos,
  y una lectura pendiente no reemplaza un fondo recién elegido.
- El changelog de la web interpreta los saltos de línea de Windows y oculta notas
  de versiones preparadas hasta confirmar su publicación en GitHub.

## [0.1.27]

### English

- Signing configurations require a shared product version supplied by CI; mismatched
  product/version metadata is rejected before upload. The installer displays a privacy
  notice and offers a first-install opt-out of automatic update checks and AI usage,
  preserving existing settings. Public policies describe weather, city lookup and
  wallpaper downloads. Production signing still requires SignPath activation.

- Windows-visible tray icons appear beside timphop’s caret and keep their native
  left/right-click actions. Windows controls visibility; no extra setting.
  The caret keeps its overflow popup without revealing the Windows taskbar.
  Background event handling and shared snapshots avoid periodic tray polling.

- AI quota errors no longer mistake forbidden Claude requests or temporarily
  locked credential files for logout. Gemini honors GEMINI_CLI_HOME and valid
  near-expiry tokens; Antigravity keeps its own source and clears incompatible
  cached quotas. Client-specific guidance is translated into all eight languages.

- Hidden Dock recovery also watches the screen edge on single-monitor setups,
  so a covered input strip can recover without changing desktop focus. Reuses
  the shared observer; Always visible stops it when no menu bar needs it.

- Settings shows more and says less. What the menu bar can show is a grid
  of tiles, each a picture of it in the bar (the music island, AI usage
  rings, a mouse and headphones with their charge, CPU, memory and network
  speed, the bell, two displays) that lights up when on. The Dock's and the
  menu bar's visibility are three pictures (always there, revealed at the
  edge, stepping aside from a maximized window), and the Dock's fixed items
  are their icons. The notch and bubble pictures show a real menu bar, with
  the notch hanging from it and the bubbles inside it. Explanations moved to
  tooltips.

- The always-visible mascot is livelier: turned on, it says hello at once
  with a double hop; on the Dock it walks further, hops, blinks and smiles
  between shorter rests. Now and then it hops off and walks inside the menu
  bar, smaller, in its free stretch, then comes back; with the Dock hidden by
  a window, it still visits the bar. Only while the bar shows (automatic and
  intelligent hiding respected) and with animations on; one timer between
  acts, no polling. In the bar every character stands as tall (the crab,
  the cat and the mochi were smaller). Hovering it makes it smile and hop;
  clicking it, a loving face and two hops; it never takes the focus. Always
  visible is now on by default.

- Weather icons redrawn as the Weather apps show them: a glowing sun with
  a warm gradient, soft clouds with depth, a crescent moon with stars, bright
  rain, snowflakes, a lightning bolt and fog bands. The same 40 x 40
  illustrations in the Dock and the forecast, drawn once per update.

- Weather can be turned off from its Dock context menu; saves only that
  preference and stops its watchers/updates. Window previews are more compact,
  with titles above the thumbnail and a close button at the right on hover.
  Closing a window preserves the popup's monitor and paging width.

- Registered Chrome web apps keep their own Dock identity when their shortcut
  uses chrome.exe. Existing name/icon, pinning and launch handling are reused.
  Late browser identities reconcile the Dock on activation without new polling.

- The weather end of the Dock now reveals it in automatic and intelligent
  hiding modes, including during a slide. Moving between icons and the weather
  card keeps it open without magnifying the card or starting extra queries.

- Restoring a maximized app from its Dock icon places the genie overlay behind
  the Dock before showing it, removing its temporary placement above the Dock.
  No extra delays or timers.

- Dismiss residual native Start/taskbar tooltips when entering the Dock after
  minimizing the last app. Hidden-taskbar focus recovery also recognizes its
  internal controls and ignores stale events after another app takes focus.
  Other apps' tooltips and notification-area flyouts remain untouched; no polling.

- Weather popup headers now follow the selected hourly forecast, with a
  matching icon, temperature, wind and feels-like value. Click an hour to
  inspect it; Today starts with current conditions. Daily weather codes are
  used only for daily summary rows. No extra requests when changing hours.

- Weather no longer disappears and leaves an empty Dock slot when a window
  preview or app group opens, or while dragging Dock icons or files. Reuses the
  existing card while forecast requests remain paused during these interactions.

- Automatic weather location now shows its detected city in Settings, the Dock
  and the forecast popup. Resolves once after a fresh Windows fix, caches the
  name and keeps manual cities separate. Removed the saved-location helper
  text and the data-credit row from weather preferences; source credits remain
  in the project documentation and existing weather context menu.

- Fixed the weather card shifting and opening an empty gap on hover: its
  reserved space now stays rigid during icon magnification. Select a forecast
  day to view its hours, daily temperature range and sunrise/sunset. Hour paging reuses the same bounded five-day cache, with no
  extra requests or timers; Today keeps the current observation.

- Weather uses automatic Windows location by default, with an optional saved
  city in Settings → Dock → Weather. City search runs only on submission, with
  bounded requests and stale-result protection. The forecast popup removes its
  close button and footer actions; outside click and Escape still close it.
  Provider attribution stays in Settings.

- Weather explicitly releases its private Composition targets, brushes and
  drawing surfaces when closing/updating, and keeps pixel size stable during
  fractional motion to avoid redundant rasterization. Coalesced idle maintenance
  submits deferred drawing releases, preventing memory growth on repeated opens
  without a GPU wait or per-frame flush.
- Weather recovers after sleep, clock changes and temporary visual/network
  subscription failures, retaining backoff and one request at a time. Stable
  deadlines avoid rearming timers during animation. High contrast/screen-reader
  users get a native textual forecast. Failure diagnostics omit location, URLs and response content.

- Optional blue weather card inside the Dock, with current conditions,
  temperature and static sun/cloud illustrations. Reserves its own space,
  follows magnification and hiding, and adapts to a side Dock. Settings requests
  an approximate Windows location with consent; no continuous tracking.
  Refreshes every 30 min (60 in energy saver)
  while visible, with caching and bounded workers. Clicking opens a themed
  forecast popup with up to six hourly columns, five days, rain chance, wind
  and sunrise/sunset. Supports outside-click, Escape and keyboard controls;
  opening reuses cached data without forcing a request or starting UI polling.

- Optional persistent mascot for all six characters: rests on the visible Dock,
  blinks and takes short walks between events. Yields to Dock interactions and
  full-screen apps, pauses on lock, and stays static in energy saver/reduced
  motion. Cached poses and sparse timers replace continuous idle polling.

- Dock context menus now inherit the full Dock material, and the language menu
  inherits the menu bar's appearance. Window previews already follow the Dock;
  open groups now dismiss when their material or display context changes.
  Native folder submenus and accessibility fallbacks keep Windows' rendering.

- Music, AI-usage and volume popups now follow the menu bar's complete material,
  including Frosted, Clear and Liquid Glass, while keeping readable text surfaces
  and the opaque fallback when Windows disables transparency.

- Space pauses or resumes playback while the explicitly opened music popup has
  keyboard focus. Closing it restores the previous app; switching apps dismisses
  the popup. Held keys do not repeat, and no global shortcut is registered.
- Dock groups use larger mini-icons, a subtle glass highlight and a finer rim,
  following the Dock's selected material and transparency policy. Cached tiles
  also refresh when the material changes within the same light/dark palette.

- Click or drag the music panel's progress bar to seek in compatible audio and
  video players. Dragging previews the time locally and submits on release;
  track changes, lost capture and Escape cancel an unfinished gesture. Slow
  players keep only the latest pending destination, without extra polling.
- The volume icon in the menu bar opens a volume slider under it, with the
  percentage and a mute button, as the music panel shows them; another click
  closes it. Without an output device it still opens Windows' sound page
  (issue #55).
- The menu bar shows on every display, as on macOS: each display has the same
  bar at its own scale, keeps its own strip for maximized windows and hides on
  its own (full screen, automatic or intelligent hiding, revealed at its own
  top edge). The app name is dimmed on the displays where that app is not. The
  copies read nothing themselves: they draw what the primary bar reads and
  borrow its player, volume and usage readers when used, so their music, AI
  usage and volume popups open and work on their own display, one popup at a
  time. Windows' own flyouts (quick settings, notifications, networks) still
  open where Windows puts them, on the primary display. Settings → Menu bar →
  *On every display*, on by default.
- Moving the Dock to another display with the pointer no longer flashes the
  old Dock, at the other display's scale, before it slides in: the Dock's
  window stays out of view until its new content is on screen.
- The programs and the installer carry their full publisher details
  (company, copyright, file names), which unsigned programs left blank and
  antivirus heuristics distrust (issue #82).
- Badges that apps keep in Windows' notification platform now show on their
  Dock icons, as on the taskbar: the unread count of Outlook and other web
  apps installed from Edge, and of apps such as Telegram (Unigram) or
  WhatsApp. A count shows in a red pill (99+ past 99), a glyph as a red dot.
  Unlike the overlay icons of Teams or Slack, these never reach the Dock as
  calls: timphop reads them, read-only and without notification text, with
  the SQLite that ships with Windows, and checks for changes once a second
  in microseconds. They follow Windows' "Show badges on taskbar apps"
  (issue #74).
- Firefox web apps (Firefox 143+) get their own Dock icon, as on the taskbar,
  instead of joining Firefox: their shortcuts open Firefox itself with
  `-taskbar-tab`, which timphop now recognizes. A Firefox window that gets its
  private-browsing identity after it opens moves to the Private Browsing icon
  when focused, instead of staying under Firefox. Clicking Firefox no longer
  brings up a web app window. Also for LibreWolf, Waterfox, Floorp and Zen
  (issue #72).
- The Dock comes to another display sooner: about 0.2 s after the pointer
  reaches that display's bottom edge instead of about 0.4 s. The edges are
  sampled every frame only while the pointer is near one (every 80 ms
  elsewhere), the rest before moving is 180 ms instead of 250 ms, and moving
  the Dock no longer redraws the menu bar.

### Español

- Las configuraciones de firma exigen una versión común enviada por CI y rechazan
  metadatos de producto o versión incorrectos antes de subir archivos. El instalador
  muestra privacidad y permite desactivar consultas automáticas y uso de IA en una
  instalación nueva, conservando los ajustes existentes. Las políticas describen clima,
  ciudad y fondos. La firma de producción sigue pendiente de activación por SignPath.

- Los iconos visibles de la bandeja de Windows aparecen junto al caret de timphop
  y conservan sus acciones de clic izquierdo/derecho. Windows controla cuáles
  aparecen, sin ajustes adicionales. El caret mantiene su popup de iconos
  ocultos sin mostrar la barra nativa; eventos y lectura compartida evitan sondeos periódicos.

- Los errores de cuota ya no confunden rechazos de permisos de Claude ni archivos
  de sesión bloqueados temporalmente con un cierre de sesión. Gemini respeta
  GEMINI_CLI_HOME y tokens aún vigentes; Antigravity conserva su propia fuente y
  descarta cuotas guardadas de otro cliente. Avisos específicos en los ocho idiomas.

- La recuperación del Dock oculto también observa el borde con una sola pantalla,
  para recuperarse de una franja de entrada tapada sin cambiar el foco del
  escritorio. Reutiliza el observador compartido; Siempre visible lo detiene
  cuando tampoco lo necesita la barra superior.

- Ajustes muestra más y explica menos. Lo que puede mostrar la barra
  superior es una cuadrícula de tarjetas, cada una con su aspecto real en la
  barra (la isla de música, los anillos de uso de IA, un ratón y unos
  auriculares con su batería, CPU, memoria y red, la campana, dos
  pantallas), que se ilumina al activarla. La visibilidad del Dock y de la
  barra son tres dibujos (siempre visible, aparece en el borde, se aparta de
  una ventana maximizada) y los elementos fijos del Dock son sus iconos. Las
  explicaciones pasan a un tooltip. Los dibujos de muesca y burbuja muestran
  una barra real, con la muesca colgando de ella y las burbujas dentro.

- La mascota siempre visible tiene más vida: al activarla saluda al momento
  con un doble salto; en el Dock camina más, salta, parpadea y sonríe entre
  descansos más cortos. De vez en cuando se va de un salto y camina dentro de
  la barra superior, más pequeña, por su hueco libre, y vuelve; con el Dock
  oculto por una ventana, también visita la barra. Solo mientras la barra se
  ve (respeta la ocultación automática e inteligente) y con animaciones
  activadas; un temporizador entre actos, sin sondeos. En la barra todos los
  personajes miden lo mismo (el cangrejo, el gato y el mochi salían más
  pequeños). Al pasar el ratón sonríe y salta; al hacer clic, pone cara de
  cariño y salta dos veces, sin quitar el foco. «Siempre visible» viene
  activado por defecto.

- Iconos del clima redibujados como los muestran las apps del Tiempo: un sol
  luminoso con degradado cálido, nubes suaves con volumen, una luna creciente
  con estrellas, lluvia brillante, copos de nieve, un rayo y bandas de niebla.
  Las mismas ilustraciones en el Dock y en el pronóstico, dibujadas una vez
  por actualización.

- El clima se puede desactivar desde su menú contextual del Dock; guarda solo
  esa preferencia y detiene sus suscripciones/actualizaciones. Previews más
  compactas, título encima y cierre a la derecha al hacer hover. Cerrar una
  ventana conserva el monitor y el ancho de paginación del popup.

- Las apps web registradas de Chrome conservan su identidad en el Dock aunque
  el acceso directo use chrome.exe. Reutilizan nombre/icono, anclaje y apertura.
  Las identidades tardías actualizan la agrupación al activarse, sin nuevo sondeo.

- El extremo del clima permite revelar el Dock en ocultación automática e
  inteligente, incluso durante el deslizamiento. Pasar entre iconos y tarjeta
  lo mantiene abierto sin ampliar el clima ni añadir consultas.

- Al restaurar una app maximizada desde su icono, la copia de la animación se
  coloca detrás del Dock antes de mostrarse, eliminando su colocación transitoria
  por encima del Dock. Sin retrasos ni timers extra.

- Se descartan las etiquetas nativas residuales de Inicio/barra de Windows al
  entrar al Dock tras minimizar la última app. La recuperación del foco reconoce
  controles internos y descarta eventos antiguos si otra app ya tiene el foco.
  No afecta tooltips de otras apps ni el panel de iconos ocultos; sin sondeo.

- La cabecera del popup sigue el pronóstico de la hora seleccionada: icono,
  temperatura, viento y sensación coherentes. Clic en una hora para consultarla;
  Hoy empieza con las condiciones actuales. El código diario solo se usa en
  las filas de resumen por días. Cambiar de hora no hace peticiones adicionales.

- La tarjeta del clima ya no desaparece ni deja un hueco al abrir previews de
  ventanas o grupos, ni al arrastrar iconos o archivos. Reutiliza la tarjeta y
  mantiene pausadas las consultas meteorológicas durante esas interacciones.

- La ubicación automática del clima muestra la ciudad detectada en Ajustes,
  el Dock y el popup. Resuelve el nombre tras un fix reciente de Windows y lo
  reutiliza sin consultas periódicas; la ciudad manual se guarda por separado.
  Eliminados el aviso de ubicación guardada y la fila de créditos de esta
  sección; las fuentes siguen en la documentación y el menú contextual del clima.

- Corregido el desplazamiento y hueco al pasar el cursor sobre el clima: su
  espacio permanece rígido durante la ampliación de iconos. Seleccionar un día
  muestra sus horas, rango diario de temperatura y amanecer/atardecer. Las páginas de horas usan la misma caché acotada de cinco
  días, sin peticiones ni timers extra; Hoy conserva la observación actual.

- El clima usa por defecto la ubicación automática de Windows y permite elegir
  una ciudad en Ajustes → Dock → Clima. La búsqueda solo consulta al enviarla,
  con peticiones limitadas y descarte de respuestas antiguas. El popup elimina
  la cruz y las acciones inferiores; sigue cerrándose con clic fuera y Esc.
  Los créditos del proveedor quedan en Ajustes.

- El clima libera expresamente sus targets, brushes y superficies de dibujo
  privados al cerrar/actualizar. Su tamaño en píxeles se mantiene estable
  durante el movimiento fraccional para evitar rasterizaciones innecesarias.
  El mantenimiento de reposo agrupa la liberación gráfica diferida, evitando
  crecimiento de memoria en aperturas repetidas sin esperar a la GPU ni vaciar
  la cola en cada fotograma.
- El clima se recupera tras suspensión, cambios de hora y fallos temporales de
  vista/suscripción de red, respetando backoff y una única petición. Los plazos
  estables evitan rearmar timers durante las animaciones. Alto contraste/lector
  de pantalla usa un pronóstico nativo de texto. Diagnóstico sin ubicación, URL ni contenido.

- Tarjeta azul de clima opcional dentro del Dock, con condición, temperatura
  e ilustraciones estáticas de sol y nubes. Reserva su propio espacio, acompaña
  la ampliación y ocultación y se adapta a los docks laterales.
  Ajustes solicita una ubicación aproximada de Windows con permiso, sin
  seguimiento continuo. Actualiza cada 30 min (60 en ahorro) mientras es visible,
  con caché y trabajador acotado. Al pulsar abre un popup del tema elegido, con
  hasta seis columnas horarias, cinco días, lluvia, viento y amanecer/atardecer.
  Cierra con clic fuera o Escape y admite teclado; abrirlo reutiliza la caché
  sin forzar consultas ni añadir sondeos de interfaz.

- Mascota permanente opcional para los seis personajes: descansa sobre el Dock
  visible, parpadea y da paseos cortos entre eventos. Cede ante la interacción
  y pantalla completa, se pausa al bloquear y queda estática en ahorro de energía
  o movimiento reducido. Poses en caché y temporizadores espaciados, sin sondeo continuo.

- Los menús de clic derecho heredan el material completo del Dock y el selector
  de idioma sigue la apariencia de la barra superior. Las previsualizaciones ya
  siguen el Dock; los grupos abiertos se cierran si cambia su material o pantalla.
  Los submenús nativos de carpetas y el modo accesible conservan el diseño de Windows.

- Los popups de música, uso de IA y volumen siguen el material completo de la
  barra superior: esmerilado, transparente y Liquid Glass, manteniendo la lectura
  del texto y el fondo opaco cuando Windows desactiva la transparencia.

- Espacio pausa o reanuda mientras el popup musical abierto con un clic tenga
  el foco. Cerrarlo devuelve el foco a la app anterior; cambiar de app cierra
  el popup. Mantener la tecla no repite la acción y no hay un atajo global.
- Los grupos del Dock tienen miniiconos mayores, reflejo suave y borde fino,
  siguiendo el material y la transparencia elegidos para el Dock. La caché
  también se renueva al cambiar de material sin cambiar la paleta clara/oscura.

- Pulsa o arrastra el progreso del panel multimedia para adelantar o retroceder
  en reproductores de audio y vídeo compatibles. El arrastre previsualiza el
  tiempo y envía el cambio al soltar; cambiar de pista, perder captura o Escape
  cancela un gesto sin terminar. Solo se conserva el último destino pendiente,
  sin consultas periódicas adicionales.
- El icono de volumen de la barra superior abre un control deslizante debajo,
  con el porcentaje y un botón de silencio, como en el panel de música; otro
  clic lo cierra. Sin dispositivo de salida sigue abriendo la página de sonido
  de Windows (issue #55).
- La barra superior aparece en todas las pantallas, como en macOS: cada una
  tiene la misma barra a su escala, reserva su propia franja para las ventanas
  maximizadas y se oculta por su cuenta (pantalla completa, ocultación
  automática o inteligente, y se revela en su propio borde superior). El
  nombre de la app se atenúa en las pantallas donde no está. Las copias no
  leen nada por sí mismas: dibujan lo que lee la barra principal y toman
  prestados sus lectores de reproducción, volumen y uso al usarlas, así que
  sus paneles de música, uso de IA y volumen se abren y funcionan en su propia
  pantalla, uno a la vez. Los paneles propios de Windows (ajustes rápidos,
  notificaciones, redes) se siguen abriendo donde los pone Windows, en la
  pantalla principal. Ajustes → Barra superior → *En todas las pantallas*,
  activado por defecto.
- Al llevar el Dock a otra pantalla con el puntero ya no destella el Dock
  anterior, a la escala de la otra pantalla, antes de entrar deslizándose: la
  ventana del Dock queda fuera de la vista hasta que su contenido nuevo está
  en pantalla.
- Los programas y el instalador llevan sus datos de editor completos
  (empresa, copyright, nombres de archivo), que iban vacíos y que las
  heurísticas de los antivirus miran con desconfianza en programas sin firma
  (issue #82).
- Las insignias que las apps guardan en la plataforma de notificaciones de
  Windows ya aparecen en sus iconos del Dock, como en la barra de tareas: los
  no leídos de Outlook y otras apps web instaladas desde Edge, y de apps como
  Telegram (Unigram) o WhatsApp. Un número va en una píldora roja (99+ a
  partir de 99) y un glifo, como un punto rojo. A diferencia de los iconos
  superpuestos de Teams o Slack, estas nunca llegan al Dock como llamadas:
  timphop las lee, solo lectura y sin el texto de las notificaciones, con el
  SQLite que trae Windows, y comprueba si cambian una vez por segundo en
  microsegundos. Siguen el ajuste de Windows «Mostrar distintivos en las
  aplicaciones de la barra de tareas» (issue #74).
- Las apps web de Firefox (Firefox 143+) tienen su propio icono en el Dock,
  como en la barra de tareas, en vez de unirse a Firefox: sus accesos directos
  abren el propio Firefox con `-taskbar-tab`, que timphop ahora reconoce. Una
  ventana de Firefox que recibe su identidad de navegación privada después de
  abrirse pasa al icono de Navegación privada al enfocarla, en vez de quedarse
  en Firefox. Pulsar Firefox ya no trae una ventana de app web. También para
  LibreWolf, Waterfox, Floorp y Zen (issue #72).
- El Dock llega antes a otra pantalla: unos 0,2 s después de que el puntero
  toque su borde inferior, en vez de unos 0,4 s. Los bordes se miran en cada
  fotograma solo mientras el puntero está cerca de uno (cada 80 ms en el
  resto), la espera antes de mudarse baja de 250 a 180 ms, y mudar el Dock ya
  no redibuja la barra superior.

## [0.1.26]

### English

- The browser-profile shortcut test accepts Windows runners whose temporary
  directory uses an 8.3 alias, without weakening profile identity checks.
- Accessory battery detection recovers stopped Windows discovery sources separately.
  Temporary USB errors preserve recent readings; disconnects and expiry clear them.
  Audio output changes keep the mouse reader and query schedule intact. HID++ has
  more time to finish slow G305 exchanges, with bounded, throttled failure diagnostics
  and the same normal 60-second interval.
- Selecting a mascot in Settings plays a five-second walk and greeting on the
  Dock. Selecting it again replays the demo; rapid choices replace the current
  preview instead of queuing animations. Windows animation preferences apply.
- Browser profiles now have separate Dock entries with the name and avatar
  published by Chrome. Pins and profile shortcuts reopen the right profile;
  compatible Edge, Brave, Vivaldi and Chromium metadata uses the same path.
  Profile avatars sit above the icon's upper-right corner without shrinking it.
  Generic browser entries no longer linger in recents after profile detection.
  Rechecking an unchanged avatar reuses its visual without rebuilding the Dock.
  Images load through the
  existing cached workers, without Explorer interception or background polling.
- Uninstall now waits for the Dock and watchdog to stop, restores the original
  Windows taskbar autohide preference and checks the result before deleting its
  backup. The uninstaller can restore it even if timphop.exe is missing. Failed
  verification stops uninstall before removing recovery data; an existing user
  preference for autohide remains enabled.
- Four more selectable wallpapers: a lakeside sunset, the Golden Gate Bridge,
  misty green hills and blue abstract waves. Small previews are bundled; full
  images are downloaded and integrity-checked when selected.
- Eight wallpaper choices now use refreshed images without changing their IDs.
  Their originals remain available at the old URLs for earlier app versions.

### Español

- La prueba de accesos directos de perfiles funciona si la carpeta temporal del
  runner usa un alias 8.3 de Windows, conservando la comprobación de identidad.
- La batería de accesorios recupera por separado los detectores detenidos de Windows.
  Los errores USB temporales conservan lecturas recientes; desconectar o caducar
  las retira. Cambiar la salida de audio conserva el lector del mouse y sus plazos.
  HID++ dispone de más margen para respuestas lentas del G305, con diagnósticos
  acotados y limitados, manteniendo el intervalo normal de 60 segundos.
- Elegir una mascota en Ajustes muestra una caminata y saludo de cinco segundos
  sobre el Dock. Pulsarla de nuevo repite la demostración; las elecciones rápidas
  sustituyen la anterior sin acumular animaciones. Respeta las animaciones de Windows.
- Los perfiles del navegador tienen entradas independientes en el Dock con el
  nombre y avatar publicados por Chrome. Los anclajes y accesos directos abren
  el perfil correcto; se aprovechan los mismos datos en Edge, Brave, Vivaldi y
  Chromium compatibles. El avatar queda sobre la esquina superior derecha sin
  reducir el icono. La detección de perfiles no deja un navegador genérico
  duplicado en recientes. Revisar un avatar sin cambios reutiliza su visual
  sin reconstruir el Dock.
  Las imágenes usan los trabajadores y la caché existentes, sin intervenir
  Explorer ni añadir sondeos periódicos.
- La desinstalación espera al cierre del Dock y su guardián, restaura el autohide
  original de Windows y comprueba el resultado antes de borrar el respaldo.
  Puede restaurarlo aunque falte timphop.exe. Si no se confirma, se detiene antes
  de eliminar datos de recuperación; conserva el autohide si el usuario ya lo tenía.
- Cuatro fondos más para elegir: un atardecer junto al lago, el puente Golden
  Gate, colinas verdes con niebla y ondas abstractas azules. Se incluyen
  miniaturas; la imagen completa se descarga y verifica al seleccionarla.
- Ocho fondos muestran imágenes renovadas sin cambiar sus IDs. Las imágenes
  originales siguen disponibles en sus rutas anteriores para versiones previas.

## [0.1.25]

### English

- Fixed the Dock jumping back to a display it had been brought to after the
  displays changed: with Windows+P switching between "PC screen only" and
  "Extend", or a monitor unplugged or rearranged, a hiding Dock now goes back
  to the primary display until the pointer brings it elsewhere, instead of
  reappearing on the other one (or on whatever display took its place). After
  displays change, or Windows rescales the Dock between displays with different
  scaling, the Dock is rebuilt at once.
- Fixed the Dock staying invisible, frozen or at the other display's scale for
  a second or more when brought to another display with the pointer: its
  window moved under a still pointer before Windows noticed the pointer in it,
  and the Dock and Windows then passed "the pointer left" back and forth at
  full speed, blocking the Dock until the mouse moved. The Dock now looks again
  once Windows has caught up. The log notes display changes, when the Dock
  moves to another display, and why it did not when the pointer rested on
  another display's edge.
- Store apps show their logo without the coloured square behind it, as their
  taskbar button does (issue #73): timphop uses the package's own logo, its light
  form on a light taskbar, and the shell's image only for apps without one.
- Apps' unread indicators show on their Dock icons, as on the taskbar (issue
  #65): the red dot or count Slack, Zoom or Teams put on their taskbar button
  appears at the top right of their icon, in place of the attention dot. timphop
  follows Windows' "Show badges on taskbar apps" setting, without a separate
  switch in Settings, and returns overlay handling to Explorer when badges are
  disabled or timphop exits. An app already open when timphop starts may need a
  restart to show it.
- Release verification now also checks the final installer with Windows
  Attachment Services using its HTTPS download origin. Rejection, unavailable
  verification or changed/removed bytes stop publication before updater metadata
  is produced. This does not replace Microsoft's review of antivirus detections.

### Español

- Corregido el Dock que volvía solo a una pantalla a la que se había llevado
  después de cambiar las pantallas: al alternar con Windows+P entre «Solo
  pantalla de PC» y «Ampliar», o al desconectar o reordenar un monitor, un Dock
  que se oculta vuelve a la pantalla principal hasta que el puntero lo lleve a
  otra, en vez de reaparecer en la otra (o en la que ocupara su lugar). Tras un
  cambio de pantallas, o cuando Windows reescala el Dock entre pantallas con
  distinta escala, el Dock se reconstruye al momento.
- Corregido el Dock que se quedaba invisible, congelado o a la escala de la
  otra pantalla durante un segundo o más al llevarlo con el puntero a otra
  pantalla: su ventana se movía bajo un puntero quieto antes de que Windows
  viera el puntero dentro, y el Dock y Windows se pasaban «el puntero salió» a
  toda velocidad, bloqueando el Dock hasta mover el ratón. Ahora el Dock vuelve
  a mirar cuando Windows se ha puesto al día. El registro anota los cambios de
  pantallas, cuándo el Dock pasa a otra y por qué no lo hizo al dejar el
  puntero en el borde de otra pantalla.
- Las apps de la Tienda muestran su logo sin el cuadrado de color detrás, como
  su botón de la barra de tareas (issue #73): timphop usa el logo del paquete,
  su forma clara con la barra clara y la imagen del shell solo para las apps
  que no tienen logo propio.
- Los indicadores de mensajes sin leer de las apps se ven en sus iconos del
  Dock, como en la barra de tareas (issue #65): el punto rojo o el número que
  Slack, Zoom o Teams ponen en su botón aparece arriba a la derecha de su
  icono, en lugar del punto de atención. timphop sigue la configuración de
  Windows «Mostrar distintivos en las aplicaciones de la barra de tareas», sin
  un interruptor separado en Ajustes, y devuelve a Explorer la gestión de las
  insignias al desactivarlas o cerrar timphop. Una app ya abierta al iniciar
  timphop puede necesitar reiniciarse para mostrarlo.
- La verificación de releases comprueba además el instalador final con Windows
  Attachment Services y su origen HTTPS de descarga. Un rechazo, una comprobación
  no disponible o bytes cambiados/eliminados detienen la publicación antes de
  generar metadatos del actualizador. No sustituye la revisión de Microsoft.

## [0.1.24]

### English

- Liquid Glass replaces Aurora in Appearance for the Dock and menu bar (#67).
  Neutral edge reflections and a brighter rim approximate curved glass with
  static compositor layers, without capture or continuous animation. Frosted
  glass is unchanged. Both Windows palettes and the opaque energy/transparency
  fallback are supported; saved Aurora choices migrate to Liquid Glass.
- Five more mascots: a tabby cat, a red fox, a capybara, a mochi (a white blob
  whose mitten hands move with its mood) and a chibi girl with a bun, whose
  hands also follow her mood, in pixel art. Each has the same five expressions
  and animations as Claude's crab: happy, in love, sad with a tear, asleep, and
  walking across the Dock. Choose one under Settings > Dock; each preview uses
  its own dock sprites over a backdrop of its world. Claude's crab remains the
  default, and the website showcases all six.
- The mascot comes out for more moments, each where it belongs: under the
  battery icon when it falls to 20 % or 10 % on battery or is full while
  charging; under the network icon when the connection has been lost for a few
  seconds (brief drops say nothing) and when it is back; on the recycle bin
  when it is emptied; across the Dock to say hello the first time each day
  (after start, waking up or unlocking); in the middle of the Dock after an
  update. Without the menu bar on screen, its moments come to the Dock. An
  optional break reminder (Settings > Dock, off by default) has it yawn after
  90 minutes of work without a pause. All from events the dock already
  receives; only the reminder adds a timer, once a minute, while it is on.

### Español

- Liquid Glass sustituye a Aurora en Apariencia para el Dock y la barra (#67).
  Reflejos neutros y un borde más definido aproximan el vidrio curvo mediante
  capas estáticas del compositor, sin capturas ni animación continua. Se conserva
  el esmerilado. Respeta ambas paletas de Windows y el modo opaco por energía o
  transparencia; las preferencias de Aurora migran a Liquid Glass.
- Cinco mascotas más: un gato atigrado, un zorro, un capibara, un mochi (una
  bolita blanca que mueve las manos según su ánimo) y una chica chibi con moño,
  cuyas manos también siguen su ánimo, en pixel art. Cada una comparte las cinco
  expresiones y animaciones del cangrejo de Claude: alegría, amor, tristeza con
  una lágrima, sueño y paseo por el Dock. Se eligen en Ajustes > Dock y tienen
  una vista previa con sus sprites sobre el fondo de su mundo. El cangrejo de
  Claude sigue siendo la opción predeterminada; la web muestra las seis.
- La mascota aparece en más momentos, cada uno en su sitio: bajo el icono de
  la batería cuando baja al 20 % o al 10 % sin cargador o se llena cargando;
  bajo el icono de red cuando la conexión lleva unos segundos perdida (los
  cortes breves no dicen nada) y cuando vuelve; sobre la papelera al vaciarla;
  cruzando el Dock para saludar la primera vez de cada día (al iniciar, al
  despertar o al desbloquear); en el centro del Dock tras una actualización.
  Sin la barra superior en pantalla, sus momentos van al Dock. Un recordatorio
  de descanso opcional (Ajustes > Dock, desactivado por defecto) la hace
  bostezar tras 90 minutos de trabajo sin pausa. Todo con eventos que el dock
  ya recibe; solo el recordatorio añade un temporizador, cada minuto, mientras
  está activo.

## [0.1.23]

### English

- Frosted glass now adapts to Windows' light/dark shell palette, with a lighter
  tint that reveals the backdrop while keeping text panels readable (#60).
  Material presets no longer force Settings into light or dark mode; explicit
  Light/Dark choices still work. Windows transparency and energy policies apply.
- Settings now offers 20 wallpapers in four masonry columns. Only small offline
  previews are bundled; full-resolution images download from GitHub on selection,
  are verified and cached for offline reuse. Opening the gallery does not fetch
  originals, and download failures preserve the current wallpaper.
- Changing a wallpaper from Settings now notifies the Dock directly and renews
  existing glass surfaces without waiting for a theme change. Wallpaper and DWM
  notifications preserve open previews and player controls when the theme is
  unchanged; duplicate events are coalesced without polling.
  The gallery uses Windows' persisted desktop setting and shell notification to
  reduce the interval where acrylic still shows the previous image.
- The menu bar can have a theme of its own (issue #54): turn off "Same theme
  for the menu bar" in Settings → Appearance and pick one for the menu bar and
  its panels, independently of the dock. By default it still shares the
  dock's theme, and existing settings are unchanged.
- Release now scans the final Dock, Settings and installer bytes with Microsoft
  Defender before creating updater metadata or a draft release, and retains
  hashes, signature details and scan evidence. Detections and incomplete scans
  stop publication; runtime app behavior is unchanged.
- Fixed the menu bar's "^" button starting the first hidden tray app right
  after opening the panel (issue #52). It now opens it with Space instead of
  Enter, whose key-up reached the panel's first icon, and sends no key unless
  the taskbar actually took the focus.
