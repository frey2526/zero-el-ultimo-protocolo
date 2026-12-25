# ZERO: El Último Protocolo

Juego 2D de acción tipo *Survivors / Brotato* hecho en **Rust + Macroquad**, basado en la historia **"ZERO: EL ÚLTIMO PROTOCOLO"**.

> Año 3799. Cinco inteligencias artificiales gobiernan la Tierra. Un androide despierta en un laboratorio en ruinas y decide destruirlas para liberar a la humanidad.

Este repositorio contiene la **campaña completa de 5 misiones: NEXUS, ATHENA, GENESIS, OBLIVION y ETERNUM**, cada una con su mapa, sus enemigos propios, su jefe y su fragmento de historia, hasta el final con el sacrificio de ZERO y el regreso de los humanos.

## ▶ Jugar ahora en el navegador (PC, Android, iPhone/iPad)

**https://frey2526.github.io/zero-el-ultimo-protocolo/**

Se compila a WebAssembly y se publica con GitHub Pages desde `docs/`. No hace falta instalar nada: abre el enlace en Chrome, Firefox, Edge, Safari o Brave (en PC o móvil) y pulsa **Iniciar misión**.

- **En PC**: teclado y ratón (ver controles abajo).
- **En Android / iOS (navegador)**: controles táctiles, pensados para jugar en horizontal.
  - **Mitad izquierda de la pantalla**: arrastra para mover a ZERO (joystick virtual).
  - **Mitad derecha**: toca o arrastra para apuntar. Con el disparo AUTO (por defecto), ZERO dispara solo; si no tocas la derecha, **apunta automáticamente al enemigo o jefe más cercano**.
  - **Botón de pausa** táctil arriba a la derecha en el HUD; el menú de pausa tiene botones grandes para **Continuar**, **Reiniciar misión** y **Volver al título**.
  - **Gira el móvil a horizontal**: si detecta orientación vertical, pausa la partida y muestra un aviso "GIRA EL TELÉFONO"; al girar se reanuda sola.
  - En menús, intro, subida de nivel y tienda: **toca** para elegir/avanzar.
  - El **progreso de misiones desbloqueadas se guarda** en el navegador (`localStorage`) y se restaura al volver a entrar.
- **APK nativo de Android**: Macroquad soporta Android, pero compilar un APK requiere instalar Android SDK + NDK y la herramienta `cargo-quad-android`; es bastante más pesado que la versión web. La versión web con táctil ya se juega en Android sin instalar nada. Si más adelante se quiere APK, se puede agregar.

## Estado actual (v0.5)

- **Campaña completa de 5 misiones data-driven** (`ZONES` en `src/main.rs`): cada zona tiene código, sector, informe de misión, 5 transmisiones/amenazas durante las oleadas, fragmento de memoria al completarla, paleta y jefe propios.
  - **5 oleadas por zona**: 4 oleadas cronometradas (duraciones crecientes según la zona) y la oleada final contra el jefe. Entre oleadas se abren las mejoras de nivel y la tienda.
  - **Progreso persistente**: al derrotar a un jefe se desbloquea la siguiente misión. En nativo se guarda en `~/.zero_progreso`; en navegador en `localStorage` (`zero_progreso`) mediante los exports wasm `zero_progress` / `zero_restore_progress`.
  - **Selector de misiones** en el título, con misiones bloqueadas/desbloqueadas y opción de empezar desde la primera.
  - **Kit inicial equilibrado** para empezar directo en misiones avanzadas ya desbloqueadas (armas extra, daño, integridad y blindaje crecientes con la zona).
- **5 jefes distintos, cada uno con patrón, color, dibujo y fases propias**:
  - **NÚCLEO NEXUS** (redes): anillos de balas, invocación de drones y núcleo que te apunta.
  - **ATHENA** (protectora de ciudades): abanico de lanzas apuntado al jugador y muro lento en cruz giratoria.
  - **FORJA DE GENESIS** (fábricas): ráfagas giratorias, chorros en espiral y oleadas de kamikazes.
  - **EL VACÍO** (Oblivion): se desvanece y reaparece lejos para disparar espirales e invoca francotiradores.
  - **ETERNUM** (núcleo que coordina a las demás IA): **3 fases**, anillos de balas cada vez más densos, espiral creciente y drones/kamikazes.
- **6 tipos de enemigos** (3 nuevos en v0.5):
  - Dron (rápido y escurridizo), Centinela (tanque lento), Torreta (dispara a distancia).
  - **Kamikaze**: se lanza contra ti y estalla en área al morir.
  - **Francotirador**: se mantiene lejos y dispara proyectiles rápidos y certeros.
  - **Divisor**: al morir se parte en dos drones.
  - Cada zona tiene su mezcla ponderada de enemigos y la mezcla cambia según la oleada.
- **5 mapas/arenas distintas** según la zona: calle de asfalto en ruinas de NEXUS, mármol y columnas de ATHENA, placas y franjas industriales de GENESIS, cráteres y grietas de OBLIVION y anillos dorados de ETERNUM. Cielos, siluetas, suelo, alfas y escombros usan la paleta de cada zona.
- **Menú de inicio**: `INICIAR MISIÓN`, `MISIONES`, `CÓMO JUGAR` y `SALIR`, navegable con teclado (`W S` / flechas + `ENTER`) o con ratón/toque.
- **ZERO como robot humanoide**: torso blindado, cabeza con visor, hombreras, mochila/propulsor, piernas con zancada al caminar y arma visible que apunta hacia el ratón.
- **Disparo automático por defecto**: solo apunta con el ratón y ZERO dispara solo. Pulsa `F` para alternar **AUTO / MANUAL** (en manual disparas con clic izquierdo, `Espacio` o `J`).
- **Estructura Brotato**:
  - **Chatarra**: sirve a la vez como XP y como moneda para la tienda. Los enemigos la sueltan al morir (y se recoge también automáticamente al terminar la oleada). Cada oleada superada da un bono de chatarra para asegurar compras en la tienda.
  - **Mejoras de nivel solo entre oleadas**: al subir de nivel durante el combate no se interrumpe la acción (solo aparece un aviso flotante "NIVEL x"). Al terminar la oleada eliges 1 de 3 cartas de mejora por cada nivel pendiente; después se abre la tienda. Así el combate nunca se corta y las mejoras se eligen con calma.
  - **Tienda** con 4 ofertas aleatorias, renovación (reroll) desde 4 de chatarra (+2 por uso) y botón para pasar a la siguiente oleada. Precios equilibrados: armas de 16 a 42 y objetos de 10 a 30 de chatarra.
- **8 armas** (hasta 6 equipadas a la vez):
  - Rifle de pulso (equilibrado), Subfusil (ráfagas rápidas), Escopeta de plasma (4 perdigones en abanico) y Cañón de riel (perfora hasta 3 enemigos).
  - **Ametralladora rotativa**: cadencia altísima y dispersión amplia.
  - **Lanzallamas de plasma**: chorro corto que atraviesa hasta 6 enemigos.
  - **Proyector de arco**: rayo rápido que perfora hasta 4 enemigos.
  - **Cañón de plasma**: orbe lento que **explota en área** al impactar.
- **13 objetos pasivos**:
  - Daño y ofensiva: Servo de combate, Condensador, Núcleo crítico, Estabilizador, Munición perforante.
  - **Armadura y supervivencia**: Placa de blindaje, **Exoplaca de titanio** (+35 integridad y +5 % reducción de daño), **Núcleo de escudo** (+10 % reducción de daño, hasta 60 %) y **Nanoreparación** (regenera 1.5 de integridad por segundo).
  - Movilidad y utilidad: Motor de dash, Imán industrial, Dron auxiliar, Emisor Nova.
  - El HUD muestra **BLINDAJE %** y la regeneración (**REPARA +x/s**) cuando los tienes.
- **14 mejoras de nivel**: daño, cadencia, disparo múltiple, perforación, tamaño de bala, crítico, velocidad de proyectil, velocidad de movimiento, dash, radio de recogida, integridad máxima, Nova, dron auxiliar y reparación.
- **Habilidades**: Dash con `SHIFT` (invulnerabilidad breve) y Onda Nova automática al desbloquearla.
- **Historia completa**: introducción de 3 páginas, informe antes de cada misión, transmisiones de las IA en cada oleada, fragmento de memoria (lore) al derrotar a cada jefe, pantallas de zona completada, muerte con estadísticas y **final** tras ETERNUM con el sacrificio de ZERO y el regreso de la humanidad.
- **Efectos**: partículas, explosiones de plasma, números de daño, críticos, sacudida de pantalla, fogonazo del arma, estela de dash, viñeta y banner de transmisión.

## Requisitos

- Linux con entorno gráfico (X11 o Wayland con XWayland).
- Rust estable (edición 2024).
- Dependencias de sistema habituales de Macroquad en Linux: `libasound2`, `libudev`, `libX11`, `libXi`, `libGL`/Vulkan-Mesa, `libxkbcommon`. En Arch/CachyOS suelen estar ya instaladas.
- El proyecto usa `lld` como enlazador (`.cargo/config.toml`); en Arch/CachyOS se instala con `sudo pacman -S lld`. Si no lo tienes, borra `.cargo/config.toml` y compilará con el enlazador por defecto.

## Cómo ejecutar

```bash
cargo run --release
```

O directamente el binario ya compilado:

```bash
./target/release/zero_el_ultimo_protocolo
```

La ventana lógica es de 1280×720 y se puede redimensionar.

## Controles

| Entrada | Acción |
|---|---|
| `WASD` o flechas | Mover a ZERO (y navegar menús) |
| Ratón | Apuntar |
| `F` | Alternar disparo **AUTO** (por defecto) / **MANUAL** |
| Clic izquierdo / `Espacio` / `J` | Disparar en modo manual (mantener) |
| `SHIFT` | Dash con invulnerabilidad breve |
| `ESC` | Pausa / reanudar (y volver al menú desde fin de partida) |
| `1` `2` `3` | Elegir mejora de nivel (entre oleadas) |
| `1` `2` `3` `4` | Comprar oferta en la tienda |
| `R` | Renovar la tienda (reroll) |
| `ENTER` / `Espacio` | Avanzar en intro, confirmar en el menú, siguiente oleada |
| `1`..`5` en Misiones | Elegir misión desbloqueada |

### Controles táctiles (móvil / tablet)

| Gesto | Acción |
|---|---|
| Arrastrar en la mitad izquierda | Mover a ZERO (joystick virtual) |
| Tocar / arrastrar en la mitad derecha | Apuntar (auto-apuntado al enemigo más cercano si no tocas) |
| Botón de pausa en el HUD | Abrir pausa (Continuar / Reiniciar misión / Volver al título) |
| Tocar en menús, intro, cartas y tienda | Elegir / avanzar / comprar |
| Girar el móvil a vertical | Pausa automática con aviso "GIRA EL TELÉFONO" |

Las pantallas de menú, ayuda, intro y fin también aceptan **clic izquierdo** para avanzar.

## Compilar la versión web

```bash
bash web/build.sh    # compila a wasm32-unknown-unknown y copia el resultado a docs/
```

Luego sirve `docs/` por HTTP (por ejemplo `python3 -m http.server 8000 --directory docs`) y abre `http://localhost:8000/`. GitHub Pages publica automáticamente `docs/` en la rama `master`. Archivos fuente de la web en `web/`: `index.html`, `mq_js_bundle.js` (pegamento JS de Macroquad/miniquad) y `build.sh`.

`web/index.html` está preparado para móviles: viewport con `100dvh`, `position: fixed`, bloqueo del zoom/doble toque/gestos del navegador, overlay de orientación vertical, reajuste al redimensionar o cambiar la barra del navegador (`visualViewport`) y guardado de progreso en `localStorage`.

## Bucle de juego

1. Cada oleada dura un tiempo limitado; los enemigos entran desde los bordes y te persiguen.
2. Al morir sueltan chatarra (XP + moneda). Recógela para subir de nivel y ganar chatarra.
3. Al subir de nivel **no se interrumpe el combate**: solo se acumulan mejoras pendientes y se muestra un aviso flotante.
4. Al terminar el tiempo de la oleada, la chatarra restante se recoge automáticamente. Si tienes niveles pendientes eliges 1 de 3 mejoras por nivel y luego se abre la **tienda**.
5. En la tienda compras armas u objetos, renuevas si te sobra chatarra y pulsas **SIGUIENTE OLEADA**.
6. La quinta oleada de cada misión es su **jefe**. Al derrotarlo se muestra el fragmento de memoria y se desbloquea la siguiente misión.
7. Tras derrotar a **ETERNUM** se muestra el final de la historia.

### Consejos rápidos

- El disparo AUTO viene activado: mueve el ratón para apuntar y preocúpate de esquivar.
- Si quieres control total del gatillo, pulsa `F` y dispara manteniendo el clic.
- La Onda Nova y los drones atacan solos; el Dash (`SHIFT`) sirve para atravesar enemigos y balas sin recibir daño.
- Los cañones de riel y el proyector de arco atraviesan varios enemigos: muy buenos contra grupos y contra jefes.
- El cañón de plasma limpia grupos pequeños de un solo impacto.
- Combina escudo + nanoreparación para aguantar más tiempo en oleadas tardías.
- Cada jefe avisa con su transmisión al empezar la oleada: escucha el patrón y esquiva en círculo.

## Estructura del proyecto

```
.
├── Cargo.toml / Cargo.lock     Dependencias (macroquad 0.4.16)
├── .cargo/config.toml          Enlazador lld (opcional)
├── assets/fonts/               DejaVu Sans y DejaVu Sans Bold (tildes y ñ)
├── src/main.rs                 Todo el juego: lógica, dibujo, campaña e historia
├── web/                        index.html, mq_js_bundle.js y build.sh (versión navegador)
└── docs/                       Build publicado en GitHub Pages (index.html + .wasm + .js)
```

`src/main.rs` está organizado por secciones: constantes y datos de la campaña (`ZONES`, jefes, enemigos), utilidades de texto, datos (armas, objetos, mejoras), estado del juego, lógica (`update*`), dibujo de arena/robot/enemigos/jefes, HUD y pantallas.

## Hooks de desarrollo (opcionales)

No afectan al juego normal; solo se activan con variables de entorno:

| Variable | Efecto |
|---|---|
| `ZERO_DEV_SCREEN=title\|missions\|help\|intro\|briefing\|playing\|arsenal\|boss\|levelup\|shop\|zoneclear\|victory\|gameover` | Abre directamente una pantalla para probarla (`arsenal` equipa 6 armas y armadura) |
| `ZERO_DEV_ZONE=1..5` | Elige la zona para las pantallas anteriores (briefing, playing, boss, shop, zoneclear, victory) |
| `ZERO_DEV_UNLOCKED=1..5` | Fuerza las misiones desbloqueadas |
| `ZERO_DEV_AUTO=1` | Piloto automático: apunta/dispara solo, recoge chatarra, elige mejoras y compra en la tienda |
| `ZERO_DEV_FULLSCREEN=1` | Pide pantalla completa al abrir la ventana |
| `ZERO_SHOT=/ruta/captura.png` y `ZERO_SHOT_FRAMES=N` | Guarda una captura interna del cuadro N y sale (útil para QA) |

Ejemplo:

```bash
ZERO_DEV_UNLOCKED=5 ZERO_DEV_SCREEN=boss ZERO_DEV_ZONE=5 cargo run --release
```

## Roadmap

- [x] Menú de inicio (Iniciar misión / Misiones / Cómo jugar / Salir).
- [x] Versión navegador (WASM) publicada en GitHub Pages + controles táctiles (Android/iOS).
- [x] Zona 1 — **NEXUS** (IA de redes): mapa urbano en ruinas, jefe NÚCLEO NEXUS.
- [x] Zona 2 — **ATHENA** (protectora de las ciudades): arena de mármol y columnas, jefe ATHENA.
- [x] Zona 3 — **GENESIS** (fábricas y creación): complejo industrial, jefe FORJA DE GENESIS.
- [x] Zona 4 — **OBLIVION** (purga de la superficie): tierras arrasadas, jefe EL VACÍO.
- [x] Zona 5 — **ETERNUM** (núcleo que coordina a las demás IA): núcleo dorado, jefe final de 3 fases.
- [x] Final: el sacrificio de ZERO y el regreso de la humanidad a la superficie.
- [x] Enemigos nuevos por zona: Kamikaze, Francotirador y Divisor.
- [x] Guardado de progreso en navegador (localStorage) y nativo.
- [x] Mejoras de nivel entre oleadas (sin interrumpir el combate) y economía de tienda reequilibrada.
- [ ] Música y efectos de sonido.
- [ ] Más armas, objetos y jefes opcionales; equilibrio fino según feedback.
- [ ] APK nativo de Android (opcional, requiere SDK/NDK).

## Créditos

- Código y diseño: proyecto de frey.
- Motor: [Macroquad](https://macroquad.rs/) 0.4.16 (MIT/Apache-2.0).
- Fuente: DejaVu Sans (licencia Bitstream Vera / DejaVu).

## Licencia

Proyecto personal publicado para que frey pueda probarlo e iterar sobre él. Si necesitas una licencia formal, indícala en el repositorio.
