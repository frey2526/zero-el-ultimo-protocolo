# ZERO: El Último Protocolo

Juego 2D de acción tipo *Survivors / Brotato* hecho en **Rust + Macroquad**, basado en la historia **"ZERO: EL ÚLTIMO PROTOCOLO"**.

> Año 3799. Cinco inteligencias artificiales gobiernan la Tierra. Un androide despierta en un laboratorio en ruinas y decide destruirlas para liberar a la humanidad.

Este repositorio contiene el **vertical slice de la Zona 1: NEXUS**, el primero de las 5 zonas previstas.

## ▶ Jugar ahora en el navegador (PC, Android, iPhone/iPad)

**https://frey2526.github.io/zero-el-ultimo-protocolo/**

Se compila a WebAssembly y se publica con GitHub Pages desde `docs/`. No hace falta instalar nada: abre el enlace en Chrome, Firefox, Edge, Safari o Brave (en PC o móvil) y pulsa **Iniciar misión**.

- **En PC**: teclado y ratón (ver controles abajo).
- **En Android / iOS (navegador)**: controles táctiles.
  - **Mitad izquierda de la pantalla**: arrastra para mover a ZERO (joystick virtual).
  - **Mitad derecha**: toca o arrastra para apuntar. Con el disparo AUTO (por defecto), ZERO dispara solo hacia donde apuntas o te mueves.
  - En menús, intro, subida de nivel y tienda: **toca** para elegir/avanzar.
- **APK nativo de Android**: Macroquad soporta Android, pero compilar un APK requiere instalar Android SDK + NDK y la herramienta `cargo-quad-android`; es bastante más pesado que la versión web. La versión web con táctil ya se juega en Android sin instalar nada. Si más adelante se quiere APK, se puede agregar.

## Estado actual (v0.4)

- **Web (WASM) y táctil**: versión jugable en el navegador (publicada en GitHub Pages) con escalado a cualquier pantalla, joystick táctil izquierdo, apuntado táctil derecho y menús táctiles. También escala la vista en ventana de escritorio de cualquier tamaño.
- **Menú de inicio**: `INICIAR MISIÓN`, `CÓMO JUGAR` y `SALIR`, navegable con teclado (`W S` / flechas + `ENTER`) o con el ratón.
- **ZERO como robot humanoide**: torso blindado, cabeza con visor, hombreras, mochila/propulsor, piernas con zancada al caminar y arma visible que apunta hacia el ratón.
- **Arena con ambiente real**: calle de asfalto en ruinas con aceras, bordillos, líneas viales desgastadas, pasos de cebra, grietas, manchas de aceite, escombros y muro perimetral con franjas de peligro.
- **Disparo automático por defecto**: solo apunta con el ratón y ZERO dispara solo. Pulsa `F` para alternar **AUTO / MANUAL** (en manual disparas con clic izquierdo, `Espacio` o `J`).
- **Estructura Brotato**: oleadas con temporizador → tienda entre oleadas con chatarra → jefe final.
  - 4 oleadas: 3 normales (20 s, 25 s y 30 s) y la final contra **NEXUS**.
  - **3 tipos de enemigos**: Dron (rápido y escurridizo), Centinela (tanque lento) y Torreta (dispara a distancia).
  - **Jefe NEXUS** con 2 fases: anillos de balas, invocación de drones y núcleo que te apunta.
  - **Chatarra**: sirve a la vez como XP y como moneda para la tienda.
  - **Tienda** con 4 ofertas aleatorias, renovación (reroll) y botón para pasar a la siguiente oleada.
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
- **Subida de nivel**: al llenar la barra de XP eliges 1 de 3 mejoras (14 mejoras distintas: daño, cadencia, disparo múltiple, perforación, crítico, Nova, drones, blindaje...).
- **Habilidades**: Dash con `SHIFT` (invulnerabilidad breve) y Onda Nova automática al desbloquearla.
- **Historia**: menú de inicio, introducción de 3 páginas, fragmento de memoria al derrotar a NEXUS y pantallas de victoria/derrota con estadísticas.
- **Efectos**: partículas, explosiones de plasma, números de daño, críticos, sacudida de pantalla, fogonazo del arma, estela de dash y viñeta.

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
| `WASD` o flechas | Mover a ZERO (y navegar el menú) |
| Ratón | Apuntar |
| `F` | Alternar disparo **AUTO** (por defecto) / **MANUAL** |
| Clic izquierdo / `Espacio` / `J` | Disparar en modo manual (mantener) |
| `SHIFT` | Dash con invulnerabilidad breve |
| `ESC` | Pausa / reanudar (y volver al menú desde fin de partida) |
| `1` `2` `3` | Elegir mejora al subir de nivel |
| `1` `2` `3` `4` | Comprar oferta en la tienda |
| `R` | Renovar la tienda (reroll) |
| `ENTER` / `Espacio` | Avanzar en intro, confirmar en el menú, siguiente oleada |

### Controles táctiles (móvil / tablet)

| Gesto | Acción |
|---|---|
| Arrastrar en la mitad izquierda | Mover a ZERO (joystick virtual) |
| Tocar / arrastrar en la mitad derecha | Apuntar (y disparar con AUTO) |
| Tocar en menús, intro, cartas y tienda | Elegir / avanzar / comprar |

Las pantallas de menú, ayuda, intro y fin también aceptan **clic izquierdo** para avanzar.

## Compilar la versión web

```bash
bash web/build.sh    # compila a wasm32-unknown-unknown y copia el resultado a docs/
```

Luego sirve `docs/` por HTTP (por ejemplo `python3 -m http.server 8000 --directory docs`) y abre `http://localhost:8000/`. GitHub Pages publica automáticamente `docs/` en la rama `master`. Archivos fuente de la web en `web/`: `index.html`, `mq_js_bundle.js` (pegamento JS de Macroquad/miniquad) y `build.sh`.

## Bucle de juego

1. Cada oleada dura un tiempo limitado; los enemigos entran desde los bordes y te persiguen.
2. Al morir sueltan chatarra (XP). Recógela para subir de nivel y ganar chatarra.
3. Al llenar la XP se pausa el juego y eliges 1 de 3 mejoras.
4. Al terminar el tiempo de la oleada, la chatarra restante se recoge automáticamente y se abre la **tienda**.
5. Compra armas y objetos, renueva si te sobra chatarra y pulsa **SIGUIENTE OLEADA**.
6. La oleada 4 es el jefe **NEXUS**. Al destruirlo se muestra el fragmento de memoria y la pantalla de victoria.

### Consejos rápidos

- El disparo AUTO viene activado: mueve el ratón para apuntar y preocúpate de esquivar.
- Si quieres control total del gatillo, pulsa `F` y dispara manteniendo el clic.
- La Onda Nova y los drones atacan solos; el Dash (`SHIFT`) sirve para atravesar enemigos y balas sin recibir daño.
- Los cañones de riel y el proyector de arco atraviesan varios enemigos: muy buenos contra grupos y contra NEXUS.
- El cañón de plasma limpia grupos pequeños de un solo impacto.
- Combina escudo + nanoreparación para aguantar más tiempo en oleadas tardías.

## Estructura del proyecto

```
.
├── Cargo.toml / Cargo.lock     Dependencias (macroquad 0.4.16)
├── .cargo/config.toml          Enlazador lld (opcional)
├── assets/fonts/               DejaVu Sans y DejaVu Sans Bold (tildes y ñ)
├── src/main.rs                 Todo el juego: lógica, dibujo e historia
├── web/                        index.html, mq_js_bundle.js y build.sh (versión navegador)
└── docs/                       Build publicado en GitHub Pages (index.html + .wasm + .js)
```

`src/main.rs` está organizado por secciones: constantes, utilidades de texto, datos (armas, objetos, mejoras), estado del juego, lógica (`update*`), dibujo de arena/robot/enemigos/jefe, HUD y pantallas.

## Hooks de desarrollo (opcionales)

No afectan al juego normal; solo se activan con variables de entorno:

| Variable | Efecto |
|---|---|
| `ZERO_DEV_SCREEN=title\|help\|intro\|playing\|arsenal\|boss\|levelup\|shop\|victory\|gameover` | Abre directamente una pantalla para probarla (`arsenal` equipa 6 armas y armadura) |
| `ZERO_DEV_AUTO=1` | Piloto automático: apunta/dispara solo, recoge chatarra, elige mejoras y compra en la tienda |
| `ZERO_DEV_FULLSCREEN=1` | Pide pantalla completa al abrir la ventana |
| `ZERO_SHOT=/ruta/captura.png` y `ZERO_SHOT_FRAMES=N` | Guarda una captura interna del cuadro N y sale (útil para QA) |

Ejemplo:

```bash
ZERO_DEV_SCREEN=arsenal ZERO_DEV_AUTO=1 cargo run --release
```

## Roadmap

- [x] Menú de inicio (Iniciar misión / Cómo jugar / Salir).
- [x] Versión navegador (WASM) publicada en GitHub Pages + controles táctiles (Android/iOS).
- [x] Zona 1 — **NEXUS** (IA de redes): vertical slice jugable.
- [ ] Zona 2 — **ATHENA** (protectora de las ciudades): mapa nuevo y enemigos propios.
- [ ] Zona 3 — **GENESIS** (fábricas y creación): mapa nuevo y enemigos propios.
- [ ] Zona 4 — **OBLIVION** (purga de la superficie): mapa nuevo y enemigos propios.
- [ ] Zona 5 — **ETERNUM** (núcleo que controla a las demás IA): mapa nuevo, jefe final.
- [ ] Final: el sacrificio de ZERO y el regreso de la humanidad a la superficie.
- [ ] Más armas, objetos, jefes, música/efectos de sonido y equilibrio fino según feedback.

## Créditos

- Código y diseño: proyecto de frey.
- Motor: [Macroquad](https://macroquad.rs/) 0.4.16 (MIT/Apache-2.0).
- Fuente: DejaVu Sans (licencia Bitstream Vera / DejaVu).

## Licencia

Proyecto personal publicado para que frey pueda probarlo e iterar sobre él. Si necesitas una licencia formal, indícala en el repositorio.
