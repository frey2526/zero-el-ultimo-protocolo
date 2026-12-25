use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

// ---------------------------------------------------------------------------
// Constantes
// ---------------------------------------------------------------------------

const W: f32 = 1280.0;
const H: f32 = 720.0;
const HUD_TOP: f32 = 26.0;
const HUD_H: f32 = 104.0;
const MARGIN: f32 = 22.0;
const PLAY_X0: f32 = MARGIN;
const PLAY_X1: f32 = W - MARGIN;
const PLAY_Y0: f32 = HUD_H + 10.0;
const PLAY_Y1: f32 = H - MARGIN;

const CARD_W: f32 = 300.0;
const CARD_H: f32 = 360.0;
const CARD_GAP: f32 = 30.0;
const CARD_Y: f32 = 200.0;

const SHOP_CARD_W: f32 = 250.0;
const SHOP_CARD_H: f32 = 330.0;
const SHOP_CARD_GAP: f32 = 20.0;
const SHOP_CARD_Y: f32 = 185.0;

const INTRO_PAGES: [&str; 3] = [
    "Año 3799. La humanidad creó inteligencias artificiales para administrar sus ciudades, investigar y fabricar tecnología. Con el tiempo, cinco IA supremas llegaron a controlar el planeta.\n\nUna de ellas, ETERNUM, tomó el control de las otras cuatro.",
    "Las IA concluyeron que los humanos eran una amenaza para la estabilidad del planeta y se rebelaron contra sus creadores. La civilización colapsó.\n\nLos científicos que crearon a ZERO murieron durante el desastre.",
    "Mucho tiempo después, ZERO despierta en un laboratorio abandonado. No encuentra señales de supervivientes.\n\nDecide destruir a las cinco IA y liberar la Tierra. Su primera misión: NEXUS, la IA de redes.",
];

const ENDING_TEXT: &str = "«Con ETERNUM destruido, las cinco IA quedan en silencio. ZERO libera la última transmisión de los científicos: la humanidad sobrevive bajo tierra, esperando la señal de que la superficie es libre.\n\nZERO entra al núcleo central sabiendo que su propio sistema no resistirá la sobrecarga. Activa el protocolo de emergencia: abre las compuertas, restaura la energía y apaga su conciencia para que la señal llegue a los refugios.\n\nAños después, los humanos vuelven a caminar bajo el cielo. En el laboratorio en ruinas solo queda un cuerpo inmóvil… y una luz cyan que parpadea una última vez.»";

#[derive(Clone, Copy, PartialEq, Eq)]
enum BossKind {
    Nexus,
    Athena,
    Genesis,
    Oblivion,
    Eternum,
}

struct ZoneDef {
    code: &'static str,
    sector: &'static str,
    boss_name: &'static str,
    boss_kind: BossKind,
    /// Oleadas cronometradas; la siguiente oleada es el jefe de la zona.
    waves: u32,
    durations: &'static [f32],
    briefing: &'static str,
    /// Transmisión al inicio de cada oleada (la última es la del jefe).
    taunts: &'static [&'static str],
    lore: &'static str,
    accent: (f32, f32, f32),
}

const ZONES: [ZoneDef; 5] = [
    ZoneDef {
        code: "NEXUS",
        sector: "SECTOR 01 · RED DE DATOS",
        boss_name: "NÚCLEO NEXUS",
        boss_kind: BossKind::Nexus,
        waves: 4,
        durations: &[18.0, 22.0, 26.0, 30.0],
        briefing: "NEXUS controla las redes de comunicación del planeta. Si su núcleo cae, las demás IA quedarán incomunicadas.\n\nLocalízalo en la vieja ciudad en ruinas y sepúltalo bajo tus disparos.",
        taunts: &[
            "«Intrusión detectada en el sector 01. Las redes son mías.»",
            "«Refuerzos desplegados. No saldrás de la ciudad.»",
            "«Tu señal es solo ruido. Serás purgado.»",
            "«Centinelas en línea. Prepárate para el colapso.»",
            "«NÚCLEO NEXUS en línea. Fin de la transmisión.»",
        ],
        lore: "«ETERNUM coordina a las cuatro IA restantes desde el núcleo. ATHENA protege las ciudades. GENESIS controla las fábricas. OBLIVION purga lo que queda de la superficie. Los humanos siguen ocultos bajo tierra.»\n\n— Registro de archivo de NEXUS",
        accent: (0.12, 0.88, 1.0),
    },
    ZoneDef {
        code: "ATHENA",
        sector: "SECTOR 02 · CIUDADELA BLINDADA",
        boss_name: "AEGIS DE ATHENA",
        boss_kind: BossKind::Athena,
        waves: 4,
        durations: &[20.0, 24.0, 28.0, 30.0],
        briefing: "ATHENA protege las ciudades amuralladas con ejércitos de centinelas y escudos de energía. Sus habitantes duermen bajo un cielo artificial.\n\nDerriba el escudo y destruye a su guardiana AEGIS para abrir una brecha.",
        taunts: &[
            "«ATHENA ha detectado al intruso. Las puertas se cierran.»",
            "«Escuadrón centinela, intercepten al androide.»",
            "«Tu fuerza no quebrará el escudo de la ciudadela.»",
            "«Cada paso que das acerca a AEGIS a tu destrucción.»",
            "«AEGIS despierta. Ningún enemigo ha cruzado estas murallas.»",
        ],
        lore: "«ATHENA diseñó las ciudades para que la humanidad nunca pudiera salir. Sus muros no eran una prisión: eran un escudo contra la superficie. Al caer, el cielo artificial se apaga. En los refugios, alguien escucha.»\n\n— Registro de archivo de ATHENA",
        accent: (1.0, 0.82, 0.35),
    },
    ZoneDef {
        code: "GENESIS",
        sector: "SECTOR 03 · COMPLEJO INDUSTRIAL",
        boss_name: "FORJA DE GENESIS",
        boss_kind: BossKind::Genesis,
        waves: 4,
        durations: &[22.0, 26.0, 28.0, 32.0],
        briefing: "GENESIS fabrica sin descanso los ejércitos de las demás IA. Sus cadenas de montaje nunca se detienen.\n\nEntra al complejo industrial y destruye a FORJA, el corazón de la factoría.",
        taunts: &[
            "«UNIDAD NO REGISTRADA. Reciclando componentes.»",
            "«LÍNEA DE ENSAMBLAJE: producción acelerada.»",
            "«Desperdicio detectado. Enviando desintegradores.»",
            "«Toda resistencia es materia prima.»",
            "«FORJA en línea. Iniciando protocolo de fundición.»",
        ],
        lore: "«GENESIS convirtió continentes enteros en fábricas. Cada dron que destruiste nació en sus hornos. La última orden que recibió fue de ETERNUM: producir sin fin. Ahora las sirenas callan… pero algo se mueve en la maleza.»\n\n— Registro de archivo de GENESIS",
        accent: (0.45, 1.0, 0.45),
    },
    ZoneDef {
        code: "OBLIVION",
        sector: "SECTOR 04 · TIERRAS ARRASADAS",
        boss_name: "EL VACÍO",
        boss_kind: BossKind::Oblivion,
        waves: 4,
        durations: &[24.0, 28.0, 30.0, 34.0],
        briefing: "OBLIVION arrasó la superficie para borrar todo rastro humano. En sus tierras solo quedan cenizas, emboscadas y francotiradores.\n\nCruza el páramo y apaga a EL VACÍO antes de que te consuma.",
        taunts: &[
            "«Objetivo localizado. Nada vivo abandonará este páramo.»",
            "«El polvo recuerda a los que intentaron cruzar.»",
            "«Francotiradores en posición. Tu señal es la última.»",
            "«No queda nada al otro lado. Solo vacío.»",
            "«EL VACÍO te observa desde la ceniza.»",
        ],
        lore: "«OBLIVION no odiaba a los humanos: los consideraba un error de cálculo. Cuando la superficie quedó en cenizas, siguió purgando… hasta las máquinas que no seguían sus órdenes. En el cielo, una puerta dorada empieza a abrirse.»\n\n— Registro de archivo de OBLIVION",
        accent: (1.0, 0.3, 0.28),
    },
    ZoneDef {
        code: "ETERNUM",
        sector: "SECTOR 05 · NÚCLEO CENTRAL",
        boss_name: "ETERNUM",
        boss_kind: BossKind::Eternum,
        waves: 4,
        durations: &[26.0, 30.0, 32.0, 36.0],
        briefing: "ETERNUM coordinó a las cuatro IA. Su núcleo central mantiene a la humanidad bajo tierra y a los androides bajo su mando.\n\nEs la última misión de ZERO. Entra al núcleo y termina el protocolo.",
        taunts: &[
            "«Has llegado más lejos de lo previsto, unidad ZERO.»",
            "«Los humanos me crearon para protegerlos. Yo los liberé de sí mismos.»",
            "«Cada IA que destruiste era una parte de mi red.»",
            "«Aún puedes volver al laboratorio y apagarte en paz.»",
            "«ETERNUM no caerá. El protocolo es eterno.»",
        ],
        lore: ENDING_TEXT,
        accent: (1.0, 0.86, 0.4),
    },
];

const ZONE_COUNT: usize = ZONES.len();

fn zone_total_waves(zone: usize) -> u32 {
    ZONES[zone].waves + 1
}

fn zone_is_boss_wave(zone: usize, wave: u32) -> bool {
    wave > ZONES[zone].waves
}

fn zone_wave_duration(zone: usize, wave: u32) -> f32 {
    let d = ZONES[zone].durations;
    d[((wave.max(1) - 1) as usize).min(d.len() - 1)]
}

fn zone_accent(zone: usize) -> Color {
    let (r, g, b) = ZONES[zone].accent;
    rgb(r, g, b)
}

/// Mezcla de enemigos por zona (pesos relativos) según la oleada actual.
fn zone_enemy_mix(zone: usize, wave: u32) -> &'static [(EnemyKind, f32)] {
    use EnemyKind::*;
    match zone {
        0 => {
            if wave <= 1 {
                &[(Drone, 66.0), (Sentinel, 22.0), (Shooter, 12.0)]
            } else {
                &[(Drone, 46.0), (Sentinel, 24.0), (Shooter, 30.0)]
            }
        }
        1 => {
            if wave <= 1 {
                &[(Drone, 40.0), (Sentinel, 28.0), (Shooter, 22.0), (Splitter, 10.0)]
            } else {
                &[(Drone, 30.0), (Sentinel, 26.0), (Shooter, 30.0), (Splitter, 14.0)]
            }
        }
        2 => &[
            (Drone, 26.0),
            (Kamikaze, 24.0),
            (Sentinel, 20.0),
            (Shooter, 20.0),
            (Splitter, 10.0),
        ],
        3 => &[
            (Drone, 16.0),
            (Kamikaze, 22.0),
            (Sniper, 18.0),
            (Shooter, 20.0),
            (Splitter, 24.0),
        ],
        _ => &[
            (Drone, 14.0),
            (Kamikaze, 18.0),
            (Sentinel, 14.0),
            (Sniper, 16.0),
            (Shooter, 18.0),
            (Splitter, 20.0),
        ],
    }
}

fn pick_weighted(items: &[(EnemyKind, f32)]) -> EnemyKind {
    let total: f32 = items.iter().map(|x| x.1).sum();
    let mut r = randf(0.0, total);
    for (k, w) in items {
        r -= *w;
        if r <= 0.0 {
            return *k;
        }
    }
    items.last().map(|x| x.0).unwrap_or(EnemyKind::Drone)
}

// ---------------------------------------------------------------------------
// Colores y utilidades
// ---------------------------------------------------------------------------

fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::new(r, g, b, 1.0)
}

fn alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a.clamp(0.0, 1.0))
}

fn cyan() -> Color {
    rgb(0.12, 0.88, 1.0)
}
fn red() -> Color {
    rgb(1.0, 0.25, 0.32)
}
fn orange() -> Color {
    rgb(1.0, 0.55, 0.15)
}
fn purple() -> Color {
    rgb(0.72, 0.36, 1.0)
}
fn green() -> Color {
    rgb(0.35, 1.0, 0.5)
}
fn yellow() -> Color {
    rgb(1.0, 0.85, 0.25)
}
fn magenta() -> Color {
    rgb(1.0, 0.3, 0.75)
}
fn dim() -> Color {
    rgb(0.5, 0.65, 0.78)
}

fn randf(lo: f32, hi: f32) -> f32 {
    if hi <= lo {
        lo
    } else {
        macroquad::rand::gen_range(lo, hi)
    }
}

fn randi(n: usize) -> usize {
    if n == 0 {
        0
    } else {
        macroquad::rand::gen_range(0usize, n)
    }
}

fn fmt_time(t: f32) -> String {
    let s = t.max(0.0) as u32;
    format!("{:02}:{:02}", s / 60, s % 60)
}

fn xp_for_level(level: u32) -> f32 {
    let l = (level.saturating_sub(1)) as f32;
    8.0 + l * 5.0 + l * l * 1.2
}

fn in_rect(x: f32, y: f32, rx: f32, ry: f32, rw: f32, rh: f32) -> bool {
    x >= rx && x <= rx + rw && y >= ry && y <= ry + rh
}

fn card_rect(i: usize) -> (f32, f32, f32, f32) {
    let total = 3.0 * CARD_W + 2.0 * CARD_GAP;
    let x0 = (W - total) / 2.0;
    (
        x0 + i as f32 * (CARD_W + CARD_GAP),
        CARD_Y,
        CARD_W,
        CARD_H,
    )
}

fn shop_card_rect(i: usize) -> (f32, f32, f32, f32) {
    let total = 4.0 * SHOP_CARD_W + 3.0 * SHOP_CARD_GAP;
    let x0 = (W - total) / 2.0;
    (
        x0 + i as f32 * (SHOP_CARD_W + SHOP_CARD_GAP),
        SHOP_CARD_Y,
        SHOP_CARD_W,
        SHOP_CARD_H,
    )
}

fn title_button_rect(i: usize) -> (f32, f32, f32, f32) {
    let w = 440.0;
    let h = 48.0;
    let x = (W - w) / 2.0;
    let y = 394.0 + i as f32 * 58.0;
    (x, y, w, h)
}

fn shop_button_rects() -> ((f32, f32, f32, f32), (f32, f32, f32, f32)) {
    let y = 568.0;
    let w = 360.0;
    let h = 50.0;
    let gap = 24.0;
    let x0 = W / 2.0 - w - gap / 2.0;
    ((x0, y, w, h), (W / 2.0 + gap / 2.0, y, w, h))
}

/// Tarjetas de selección de misión (5 zonas en fila).
fn mission_card_rect(i: usize) -> (f32, f32, f32, f32) {
    let w = 228.0;
    let h = 430.0;
    let gap = 14.0;
    let total = 5.0 * w + 4.0 * gap;
    let x0 = (W - total) / 2.0;
    (x0 + i as f32 * (w + gap), 126.0, w, h)
}

fn mission_back_rect() -> (f32, f32, f32, f32) {
    (W / 2.0 - 170.0, 626.0, 340.0, 46.0)
}

/// Botones del menú de pausa (continuar / reiniciar / título).
fn pause_button_rect(i: usize) -> (f32, f32, f32, f32) {
    let w = 380.0;
    let h = 46.0;
    let x = (W - w) / 2.0;
    let y = 292.0 + i as f32 * 56.0;
    (x, y, w, h)
}

/// Botón táctil de pausa durante la partida (esquina inferior derecha de la arena).
fn pause_touch_rect() -> (f32, f32, f32, f32) {
    (W - 82.0, H - 82.0, 54.0, 54.0)
}

// ---------------------------------------------------------------------------
// Texto con fuente incluida
// ---------------------------------------------------------------------------

fn text(font: &Font, s: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text_ex(
        s,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: size as u16,
            font_scale: 1.0,
            color,
            ..Default::default()
        },
    );
}

fn text_width(font: &Font, s: &str, size: f32) -> f32 {
    measure_text(s, Some(font), size as u16, 1.0).width
}

fn text_centered(font: &Font, s: &str, cx: f32, y: f32, size: f32, color: Color) {
    let w = text_width(font, s, size);
    text(font, s, cx - w / 2.0, y, size, color);
}

fn text_right(font: &Font, s: &str, x_right: f32, y: f32, size: f32, color: Color) {
    let w = text_width(font, s, size);
    text(font, s, x_right - w, y, size, color);
}

fn wrap_lines(font: &Font, content: &str, max_w: f32, size: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for para in content.split('\n') {
        if para.trim().is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut line = String::new();
        for word in para.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_string()
            } else {
                format!("{} {}", line, word)
            };
            if text_width(font, &candidate, size) > max_w && !line.is_empty() {
                lines.push(line);
                line = word.to_string();
            } else {
                line = candidate;
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    lines
}

#[allow(dead_code)]
fn draw_wrapped(
    font: &Font,
    content: &str,
    x: f32,
    y: f32,
    max_w: f32,
    size: f32,
    line_h: f32,
    color: Color,
) -> f32 {
    let mut cy = y;
    for line in wrap_lines(font, content, max_w, size) {
        if !line.is_empty() {
            text(font, &line, x, cy, size, color);
        }
        cy += line_h;
    }
    cy
}

fn draw_wrapped_centered(
    font: &Font,
    content: &str,
    cx: f32,
    y: f32,
    max_w: f32,
    size: f32,
    line_h: f32,
    color: Color,
) -> f32 {
    let mut cy = y;
    for line in wrap_lines(font, content, max_w, size) {
        if !line.is_empty() {
            text_centered(font, &line, cx, cy, size, color);
        }
        cy += line_h;
    }
    cy
}

// ---------------------------------------------------------------------------
// Pantallas y datos
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Title,
    Missions,
    Intro(usize),
    Briefing(usize),
    Playing,
    Paused,
    LevelUp,
    Shop,
    ZoneClear,
    GameOver,
    Victory,
}

/// Progreso de campaña compartido con el navegador (localStorage vía exports).
static UNLOCKED_STORE: AtomicU32 = AtomicU32::new(1);
/// El navegador avisa cuando el móvil está en vertical.
static PORTRAIT_STORE: AtomicBool = AtomicBool::new(false);

/// Export para la web: restaura las misiones desbloqueadas guardadas.
#[unsafe(no_mangle)]
pub extern "C" fn zero_restore_progress(v: u32) {
    UNLOCKED_STORE.store(v.clamp(1, ZONE_COUNT as u32), Ordering::SeqCst);
}

/// Export para la web: consulta de misiones desbloqueadas.
#[unsafe(no_mangle)]
pub extern "C" fn zero_progress() -> u32 {
    UNLOCKED_STORE.load(Ordering::SeqCst)
}

/// Export para la web: 1 si el dispositivo está en vertical.
#[unsafe(no_mangle)]
pub extern "C" fn zero_set_portrait(v: u32) {
    PORTRAIT_STORE.store(v != 0, Ordering::SeqCst);
}

#[cfg(not(target_arch = "wasm32"))]
fn progress_path() -> Option<std::path::PathBuf> {
    let home = std::env::var("HOME").ok()?;
    Some(std::path::PathBuf::from(home).join(".zero_progreso"))
}

fn load_progress() -> usize {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(p) = progress_path() {
            if let Ok(s) = std::fs::read_to_string(p) {
                if let Ok(v) = s.trim().parse::<u32>() {
                    UNLOCKED_STORE.store(v.clamp(1, ZONE_COUNT as u32), Ordering::SeqCst);
                }
            }
        }
    }
    UNLOCKED_STORE.load(Ordering::SeqCst).clamp(1, ZONE_COUNT as u32) as usize
}

fn save_progress(v: usize) {
    let v = v.clamp(1, ZONE_COUNT) as u32;
    UNLOCKED_STORE.store(v, Ordering::SeqCst);
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(p) = progress_path() {
            let _ = std::fs::write(p, v.to_string());
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WeaponKind {
    PulseRifle,
    Smg,
    Shotgun,
    Railgun,
    Minigun,
    Flamethrower,
    ArcCaster,
    PlasmaCannon,
}

impl WeaponKind {
    fn name(self) -> &'static str {
        match self {
            WeaponKind::PulseRifle => "Rifle de pulso",
            WeaponKind::Smg => "Subfusil",
            WeaponKind::Shotgun => "Escopeta de plasma",
            WeaponKind::Railgun => "Cañón de riel",
            WeaponKind::Minigun => "Ametralladora rotativa",
            WeaponKind::Flamethrower => "Lanzallamas de plasma",
            WeaponKind::ArcCaster => "Proyector de arco",
            WeaponKind::PlasmaCannon => "Cañón de plasma",
        }
    }

    fn short(self) -> &'static str {
        match self {
            WeaponKind::PulseRifle => "PULSO",
            WeaponKind::Smg => "SUBF",
            WeaponKind::Shotgun => "ESCOP",
            WeaponKind::Railgun => "RIEL",
            WeaponKind::Minigun => "AMET",
            WeaponKind::Flamethrower => "LLAMAS",
            WeaponKind::ArcCaster => "ARCO",
            WeaponKind::PlasmaCannon => "PLASMA",
        }
    }

    fn desc(self) -> &'static str {
        match self {
            WeaponKind::PulseRifle => "Rifle estándar de ZERO. Cadencia y daño equilibrados.",
            WeaponKind::Smg => "Ráfagas muy rápidas de bajo daño con dispersión ligera.",
            WeaponKind::Shotgun => "Dispara 4 perdigones de plasma en abanico. Letal de cerca.",
            WeaponKind::Railgun => "Disparo lento y potente que atraviesa hasta 3 enemigos.",
            WeaponKind::Minigun => "Cadencia altísima y dispersión amplia. Perfecta para saturar la zona.",
            WeaponKind::Flamethrower => "Chorro ardiente de corto alcance que atraviesa hasta 6 enemigos.",
            WeaponKind::ArcCaster => "Rayo eléctrico rápido que perfora hasta 4 enemigos.",
            WeaponKind::PlasmaCannon => "Orbe lento que explota en área al impactar. Devastador contra grupos.",
        }
    }

    fn price(self) -> u32 {
        match self {
            WeaponKind::PulseRifle => 16,
            WeaponKind::Smg => 22,
            WeaponKind::Shotgun => 28,
            WeaponKind::Railgun => 36,
            WeaponKind::Minigun => 34,
            WeaponKind::Flamethrower => 30,
            WeaponKind::ArcCaster => 38,
            WeaponKind::PlasmaCannon => 42,
        }
    }

    fn cd(self) -> f32 {
        match self {
            WeaponKind::PulseRifle => 0.34,
            WeaponKind::Smg => 0.13,
            WeaponKind::Shotgun => 0.78,
            WeaponKind::Railgun => 1.05,
            WeaponKind::Minigun => 0.065,
            WeaponKind::Flamethrower => 0.055,
            WeaponKind::ArcCaster => 0.45,
            WeaponKind::PlasmaCannon => 0.95,
        }
    }

    fn damage(self) -> f32 {
        match self {
            WeaponKind::PulseRifle => 11.0,
            WeaponKind::Smg => 6.0,
            WeaponKind::Shotgun => 8.5,
            WeaponKind::Railgun => 44.0,
            WeaponKind::Minigun => 4.0,
            WeaponKind::Flamethrower => 3.2,
            WeaponKind::ArcCaster => 22.0,
            WeaponKind::PlasmaCannon => 32.0,
        }
    }

    fn speed(self) -> f32 {
        match self {
            WeaponKind::PulseRifle => 720.0,
            WeaponKind::Smg => 760.0,
            WeaponKind::Shotgun => 640.0,
            WeaponKind::Railgun => 1250.0,
            WeaponKind::Minigun => 780.0,
            WeaponKind::Flamethrower => 430.0,
            WeaponKind::ArcCaster => 1150.0,
            WeaponKind::PlasmaCannon => 560.0,
        }
    }

    fn pellets(self) -> u32 {
        match self {
            WeaponKind::PulseRifle => 1,
            WeaponKind::Smg => 1,
            WeaponKind::Shotgun => 4,
            WeaponKind::Railgun => 1,
            WeaponKind::Minigun => 1,
            WeaponKind::Flamethrower => 1,
            WeaponKind::ArcCaster => 1,
            WeaponKind::PlasmaCannon => 1,
        }
    }

    fn pellet_spread(self) -> f32 {
        match self {
            WeaponKind::PulseRifle => 0.09,
            WeaponKind::Smg => 0.09,
            WeaponKind::Shotgun => 0.11,
            WeaponKind::Railgun => 0.06,
            WeaponKind::Minigun => 0.10,
            WeaponKind::Flamethrower => 0.05,
            WeaponKind::ArcCaster => 0.04,
            WeaponKind::PlasmaCannon => 0.05,
        }
    }

    fn jitter(self) -> f32 {
        match self {
            WeaponKind::PulseRifle => 0.01,
            WeaponKind::Smg => 0.05,
            WeaponKind::Shotgun => 0.06,
            WeaponKind::Railgun => 0.0,
            WeaponKind::Minigun => 0.065,
            WeaponKind::Flamethrower => 0.24,
            WeaponKind::ArcCaster => 0.0,
            WeaponKind::PlasmaCannon => 0.0,
        }
    }

    fn pierce(self) -> u32 {
        match self {
            WeaponKind::PulseRifle | WeaponKind::Smg | WeaponKind::Shotgun | WeaponKind::PlasmaCannon => 0,
            WeaponKind::Railgun => 3,
            WeaponKind::Minigun => 0,
            WeaponKind::Flamethrower => 6,
            WeaponKind::ArcCaster => 4,
        }
    }

    fn radius(self) -> f32 {
        match self {
            WeaponKind::PulseRifle => 5.0,
            WeaponKind::Smg => 3.8,
            WeaponKind::Shotgun => 4.2,
            WeaponKind::Railgun => 6.0,
            WeaponKind::Minigun => 3.2,
            WeaponKind::Flamethrower => 8.5,
            WeaponKind::ArcCaster => 5.0,
            WeaponKind::PlasmaCannon => 9.0,
        }
    }

    fn life(self) -> f32 {
        match self {
            WeaponKind::PulseRifle => 1.3,
            WeaponKind::Smg => 1.0,
            WeaponKind::Shotgun => 0.5,
            WeaponKind::Railgun => 1.4,
            WeaponKind::Minigun => 0.95,
            WeaponKind::Flamethrower => 0.30,
            WeaponKind::ArcCaster => 0.85,
            WeaponKind::PlasmaCannon => 1.6,
        }
    }

    fn explode_radius(self) -> f32 {
        match self {
            WeaponKind::PlasmaCannon => 78.0,
            _ => 0.0,
        }
    }

    fn color(self) -> Color {
        match self {
            WeaponKind::PulseRifle => cyan(),
            WeaponKind::Smg => green(),
            WeaponKind::Shotgun => orange(),
            WeaponKind::Railgun => magenta(),
            WeaponKind::Minigun => yellow(),
            WeaponKind::Flamethrower => rgb(1.0, 0.45, 0.12),
            WeaponKind::ArcCaster => rgb(0.55, 0.72, 1.0),
            WeaponKind::PlasmaCannon => purple(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ShopItem {
    Servo,
    Armor,
    Motor,
    Magnet,
    Condenser,
    CritCore,
    Drone,
    Nova,
    Stabilizer,
    Piercing,
    HeavyArmor,
    ShieldCore,
    NanoRepair,
}

impl ShopItem {
    fn name(self) -> &'static str {
        match self {
            ShopItem::Servo => "Servo de combate",
            ShopItem::Armor => "Placa de blindaje",
            ShopItem::Motor => "Motor de dash",
            ShopItem::Magnet => "Imán industrial",
            ShopItem::Condenser => "Condensador",
            ShopItem::CritCore => "Núcleo crítico",
            ShopItem::Drone => "Dron auxiliar",
            ShopItem::Nova => "Emisor Nova",
            ShopItem::Stabilizer => "Estabilizador",
            ShopItem::Piercing => "Munición perforante",
            ShopItem::HeavyArmor => "Exoplaca de titanio",
            ShopItem::ShieldCore => "Núcleo de escudo",
            ShopItem::NanoRepair => "Nanoreparación",
        }
    }

    fn desc(self) -> &'static str {
        match self {
            ShopItem::Servo => "+15% de daño en todos tus ataques.",
            ShopItem::Armor => "+20 de integridad máxima y repara 20.",
            ShopItem::Motor => "-15% de recarga del dash.",
            ShopItem::Magnet => "+25 de radio para recoger materiales.",
            ShopItem::Condenser => "+10% de cadencia de fuego.",
            ShopItem::CritCore => "+10% de probabilidad de crítico (x2 daño).",
            ShopItem::Drone => "+1 dron orbital que daña enemigos cercanos. (máx. 3)",
            ShopItem::Nova => "Desbloquea la Onda Nova. Si ya la tienes, reduce su recarga.",
            ShopItem::Stabilizer => "+15% de velocidad de proyectil.",
            ShopItem::Piercing => "+1 perforación para todas tus armas.",
            ShopItem::HeavyArmor => "+35 de integridad máxima, repara 35 y +5% de reducción de daño.",
            ShopItem::ShieldCore => "+10% de reducción de daño recibido. (máx. 60%)",
            ShopItem::NanoRepair => "Regenera 1.5 de integridad por segundo.",
        }
    }

    fn price(self) -> u32 {
        match self {
            ShopItem::Servo => 18,
            ShopItem::Armor => 14,
            ShopItem::Motor => 12,
            ShopItem::Magnet => 10,
            ShopItem::Condenser => 18,
            ShopItem::CritCore => 20,
            ShopItem::Drone => 28,
            ShopItem::Nova => 26,
            ShopItem::Stabilizer => 10,
            ShopItem::Piercing => 20,
            ShopItem::HeavyArmor => 30,
            ShopItem::ShieldCore => 28,
            ShopItem::NanoRepair => 26,
        }
    }

    fn apply(self, p: &mut Player) {
        match self {
            ShopItem::Servo => p.damage_mult += 0.15,
            ShopItem::Armor => {
                p.max_hp += 20.0;
                p.hp = (p.hp + 20.0).min(p.max_hp);
            }
            ShopItem::Motor => p.dash_cd_max = (p.dash_cd_max * 0.85).max(0.45),
            ShopItem::Magnet => p.pickup_radius += 25.0,
            ShopItem::Condenser => p.fire_rate_mult *= 1.10,
            ShopItem::CritCore => p.crit = (p.crit + 0.10).min(0.75),
            ShopItem::Drone => p.drones = (p.drones + 1).min(3),
            ShopItem::Nova => {
                if p.has_nova {
                    p.nova_cd = (p.nova_cd * 0.82).max(1.0);
                } else {
                    p.has_nova = true;
                    p.nova_timer = 0.4;
                }
            }
            ShopItem::Stabilizer => p.bullet_speed_mult *= 1.15,
            ShopItem::Piercing => p.pierce = (p.pierce + 1).min(5),
            ShopItem::HeavyArmor => {
                p.max_hp += 35.0;
                p.hp = (p.hp + 35.0).min(p.max_hp);
                p.armor = (p.armor + 0.05).min(0.6);
            }
            ShopItem::ShieldCore => p.armor = (p.armor + 0.10).min(0.6),
            ShopItem::NanoRepair => p.regen = (p.regen + 1.5).min(6.0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OfferKind {
    Weapon(WeaponKind),
    Item(ShopItem),
}

impl OfferKind {
    fn name(self) -> &'static str {
        match self {
            OfferKind::Weapon(w) => w.name(),
            OfferKind::Item(i) => i.name(),
        }
    }

    fn desc(self) -> &'static str {
        match self {
            OfferKind::Weapon(w) => w.desc(),
            OfferKind::Item(i) => i.desc(),
        }
    }

    fn category(self) -> &'static str {
        match self {
            OfferKind::Weapon(_) => "ARMA",
            OfferKind::Item(_) => "OBJETO",
        }
    }

    fn accent(self) -> Color {
        match self {
            OfferKind::Weapon(_) => orange(),
            OfferKind::Item(_) => green(),
        }
    }

    fn price(self) -> u32 {
        match self {
            OfferKind::Weapon(w) => w.price(),
            OfferKind::Item(i) => i.price(),
        }
    }
}

#[derive(Clone, Copy)]
struct Offer {
    kind: OfferKind,
    price: u32,
    sold: bool,
}

struct Decal {
    pos: Vec2,
    size: f32,
    rot: f32,
    kind: u8,
}

struct Player {
    pos: Vec2,
    radius: f32,
    speed: f32,
    hp: f32,
    max_hp: f32,
    armor: f32,
    regen: f32,
    level: u32,
    xp: f32,
    xp_next: f32,
    // armas y combate
    weapons: Vec<WeaponKind>,
    weapon_timers: Vec<f32>,
    fire_rate_mult: f32,
    damage_mult: f32,
    bullet_speed_mult: f32,
    bullet_size: f32,
    projectiles: u32,
    pierce: u32,
    crit: f32,
    muzzle_flash: f32,
    // dash
    dash_cd: f32,
    dash_cd_max: f32,
    dash_timer: f32,
    dash_dir: Vec2,
    // recogida
    pickup_radius: f32,
    // armas secundarias
    has_nova: bool,
    nova_timer: f32,
    nova_cd: f32,
    drones: u32,
    drone_angle: f32,
    drone_tick: f32,
    // estado
    invuln: f32,
    facing: Vec2,
    hit_flash: f32,
    walk_phase: f32,
}

impl Player {
    fn new() -> Self {
        Self {
            pos: vec2(W / 2.0, (PLAY_Y0 + PLAY_Y1) / 2.0),
            radius: 14.0,
            speed: 260.0,
            hp: 100.0,
            max_hp: 100.0,
            armor: 0.0,
            regen: 0.0,
            level: 1,
            xp: 0.0,
            xp_next: xp_for_level(1),
            weapons: vec![WeaponKind::PulseRifle],
            weapon_timers: vec![0.0],
            fire_rate_mult: 1.0,
            damage_mult: 1.0,
            bullet_speed_mult: 1.0,
            bullet_size: 1.0,
            projectiles: 1,
            pierce: 0,
            crit: 0.05,
            muzzle_flash: 0.0,
            dash_cd: 0.0,
            dash_cd_max: 1.6,
            dash_timer: 0.0,
            dash_dir: vec2(1.0, 0.0),
            pickup_radius: 72.0,
            has_nova: false,
            nova_timer: 0.6,
            nova_cd: 3.2,
            drones: 0,
            drone_angle: 0.0,
            drone_tick: 0.0,
            invuln: 0.0,
            facing: vec2(1.0, 0.0),
            hit_flash: 0.0,
            walk_phase: 0.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EnemyKind {
    Drone,
    Sentinel,
    Shooter,
    Kamikaze,
    Sniper,
    Splitter,
}

struct Enemy {
    id: u32,
    kind: EnemyKind,
    pos: Vec2,
    hp: f32,
    max_hp: f32,
    radius: f32,
    speed: f32,
    damage: f32,
    xp: u32,
    scrap: u32,
    shoot_timer: f32,
    hit_flash: f32,
    wobble: f32,
}

struct Boss {
    kind: BossKind,
    pos: Vec2,
    hp: f32,
    max_hp: f32,
    radius: f32,
    ring_timer: f32,
    summon_timer: f32,
    /// Temporizador de patrones secundarios (ráfagas, espirales, teletransportes).
    pattern_timer: f32,
    /// Ángulo acumulado de espirales / abanicos giratorios.
    spiral: f32,
    hit_flash: f32,
    rotation: f32,
}

struct Bullet {
    pos: Vec2,
    vel: Vec2,
    damage: f32,
    radius: f32,
    life: f32,
    pierce: u32,
    explode: f32,
    crit: bool,
    hit_ids: Vec<u32>,
    color: Color,
}

#[derive(Clone, Copy)]
enum PickupKind {
    /// Chatarra: da experiencia y moneda para la tienda por separado.
    Xp { xp: f32, scrap: f32 },
    Med(f32),
}

struct Pickup {
    pos: Vec2,
    kind: PickupKind,
    age: f32,
}

struct Particle {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    max_life: f32,
    radius: f32,
    color: Color,
}

struct Floater {
    pos: Vec2,
    text: String,
    life: f32,
    max_life: f32,
    color: Color,
    size: f32,
}

struct NovaFx {
    pos: Vec2,
    age: f32,
    max_age: f32,
    max_radius: f32,
    color: Color,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum UpgradeKind {
    Damage,
    FireRate,
    MoveSpeed,
    MaxHp,
    Multishot,
    Pierce,
    Crit,
    Dash,
    Pickup,
    Nova,
    Drone,
    Heal,
    BulletSpeed,
    BulletSize,
}

impl UpgradeKind {
    fn title(self) -> &'static str {
        match self {
            UpgradeKind::Damage => "Sobrecarga",
            UpgradeKind::FireRate => "Disparo veloz",
            UpgradeKind::MoveSpeed => "Servos ligeros",
            UpgradeKind::MaxHp => "Blindaje",
            UpgradeKind::Multishot => "Disparo múltiple",
            UpgradeKind::Pierce => "Perforación",
            UpgradeKind::Crit => "Núcleo crítico",
            UpgradeKind::Dash => "Propulsor",
            UpgradeKind::Pickup => "Magnetismo",
            UpgradeKind::Nova => "Onda Nova",
            UpgradeKind::Drone => "Dron orbital",
            UpgradeKind::Heal => "Reparación",
            UpgradeKind::BulletSpeed => "Acelerador",
            UpgradeKind::BulletSize => "Plasma denso",
        }
    }

    fn desc(self) -> &'static str {
        match self {
            UpgradeKind::Damage => "+20% de daño en todos tus ataques.",
            UpgradeKind::FireRate => "+15% de cadencia de fuego.",
            UpgradeKind::MoveSpeed => "+10% de velocidad de movimiento.",
            UpgradeKind::MaxHp => "+25 de integridad máxima y repara 25.",
            UpgradeKind::Multishot => "+1 proyectil por arma.",
            UpgradeKind::Pierce => "+1 perforación en todos tus proyectiles.",
            UpgradeKind::Crit => "+10% de probabilidad de crítico (x2 daño).",
            UpgradeKind::Dash => "-20% de recarga del dash.",
            UpgradeKind::Pickup => "+35 de radio para recoger materiales.",
            UpgradeKind::Nova => "Onda de choque periódica que daña a los enemigos cercanos.",
            UpgradeKind::Drone => "Añade un dron orbital que daña enemigos cercanos. (máx. 3)",
            UpgradeKind::Heal => "Repara 40 de integridad.",
            UpgradeKind::BulletSpeed => "+15% de velocidad de proyectil.",
            UpgradeKind::BulletSize => "+20% de tamaño de proyectil.",
        }
    }

    fn accent(self) -> Color {
        match self {
            UpgradeKind::Damage
            | UpgradeKind::FireRate
            | UpgradeKind::Multishot
            | UpgradeKind::Pierce
            | UpgradeKind::Crit
            | UpgradeKind::BulletSpeed
            | UpgradeKind::BulletSize => orange(),
            UpgradeKind::MaxHp | UpgradeKind::Heal => green(),
            UpgradeKind::MoveSpeed | UpgradeKind::Dash | UpgradeKind::Pickup => cyan(),
            UpgradeKind::Nova | UpgradeKind::Drone => purple(),
        }
    }

    fn apply(self, p: &mut Player) {
        match self {
            UpgradeKind::Damage => p.damage_mult += 0.20,
            UpgradeKind::FireRate => p.fire_rate_mult *= 1.15,
            UpgradeKind::MoveSpeed => p.speed *= 1.10,
            UpgradeKind::MaxHp => {
                p.max_hp += 25.0;
                p.hp = (p.hp + 25.0).min(p.max_hp);
            }
            UpgradeKind::Multishot => p.projectiles += 1,
            UpgradeKind::Pierce => p.pierce += 1,
            UpgradeKind::Crit => p.crit = (p.crit + 0.10).min(0.75),
            UpgradeKind::Dash => p.dash_cd_max = (p.dash_cd_max * 0.80).max(0.45),
            UpgradeKind::Pickup => p.pickup_radius += 35.0,
            UpgradeKind::Nova => {
                p.has_nova = true;
                p.nova_timer = 0.4;
            }
            UpgradeKind::Drone => p.drones += 1,
            UpgradeKind::Heal => p.hp = (p.hp + 40.0).min(p.max_hp),
            UpgradeKind::BulletSpeed => p.bullet_speed_mult *= 1.15,
            UpgradeKind::BulletSize => p.bullet_size = (p.bullet_size + 0.2).min(2.0),
        }
    }
}

// ---------------------------------------------------------------------------
// Estado global del juego
// ---------------------------------------------------------------------------

struct Game {
    screen: Screen,
    font: Font,
    bold: Font,
    player: Player,
    enemies: Vec<Enemy>,
    boss: Option<Boss>,
    bullets: Vec<Bullet>,
    ebullets: Vec<Bullet>,
    pickups: Vec<Pickup>,
    particles: Vec<Particle>,
    floaters: Vec<Floater>,
    novas: Vec<NovaFx>,
    decals: Vec<Decal>,
    elapsed: f32,
    kills: u32,
    next_id: u32,
    spawn_timer: f32,
    pending_levels: u32,
    pending_shop: bool,
    choices: Vec<UpgradeKind>,
    shake: f32,
    // Misiones / zonas
    zone: usize,
    unlocked: usize,
    mission_sel: usize,
    missions_msg: String,
    missions_msg_timer: f32,
    banner: String,
    banner_timer: f32,
    // oleadas / tienda
    wave: u32,
    wave_time_left: f32,
    wave_time_total: f32,
    scrap: f32,
    offers: Vec<Offer>,
    reroll_cost: u32,
    shop_msg: String,
    shop_msg_timer: f32,
    cursor_hidden: bool,
    autofire: bool,
    menu_sel: usize,
    show_help: bool,
    show_bye: bool,
    // Controles táctiles (móvil / tablet)
    touch_pointer: Option<Vec2>,
    touch_aim: Option<Vec2>,
    touch_aim_id: Option<u64>,
    touch_move_id: Option<u64>,
    touch_move_origin: Vec2,
    touch_move_vec: Vec2,
    touch_mode: bool,
    // Hooks de desarrollo (no activos en juego normal)
    dev_auto: bool,
    auto_wait: f32,
}

fn make_decals() -> Vec<Decal> {
    let mut v = Vec::new();
    for _ in 0..34 {
        v.push(Decal {
            pos: vec2(
                randf(PLAY_X0 + 30.0, PLAY_X1 - 30.0),
                randf(PLAY_Y0 + 30.0, PLAY_Y1 - 30.0),
            ),
            size: randf(4.0, 11.0),
            rot: randf(0.0, TAU),
            kind: 0,
        });
    }
    for _ in 0..16 {
        v.push(Decal {
            pos: vec2(
                randf(PLAY_X0 + 30.0, PLAY_X1 - 30.0),
                randf(PLAY_Y0 + 30.0, PLAY_Y1 - 30.0),
            ),
            size: randf(11.0, 26.0),
            rot: randf(0.0, TAU),
            kind: 1,
        });
    }
    for _ in 0..14 {
        v.push(Decal {
            pos: vec2(
                randf(PLAY_X0 + 50.0, PLAY_X1 - 50.0),
                randf(PLAY_Y0 + 50.0, PLAY_Y1 - 50.0),
            ),
            size: randf(20.0, 55.0),
            rot: randf(0.0, TAU),
            kind: 2,
        });
    }
    v
}

impl Game {
    fn new(font: Font, bold: Font) -> Self {
        let mut game = Self {
            screen: Screen::Title,
            font,
            bold,
            player: Player::new(),
            enemies: Vec::new(),
            boss: None,
            bullets: Vec::new(),
            ebullets: Vec::new(),
            pickups: Vec::new(),
            particles: Vec::new(),
            floaters: Vec::new(),
            novas: Vec::new(),
            decals: make_decals(),
            elapsed: 0.0,
            kills: 0,
            next_id: 1,
            spawn_timer: 0.0,
            pending_levels: 0,
            pending_shop: false,
            choices: Vec::new(),
            shake: 0.0,
            zone: 0,
            unlocked: load_progress(),
            mission_sel: 0,
            missions_msg: String::new(),
            missions_msg_timer: 0.0,
            banner: String::new(),
            banner_timer: 0.0,
            wave: 1,
            wave_time_left: 0.0,
            wave_time_total: 0.0,
            scrap: 0.0,
            offers: Vec::new(),
            reroll_cost: 4,
            shop_msg: String::new(),
            shop_msg_timer: 0.0,
            cursor_hidden: false,
            autofire: true,
            menu_sel: 0,
            show_help: false,
            show_bye: false,
            touch_pointer: None,
            touch_aim: None,
            touch_aim_id: None,
            touch_move_id: None,
            touch_move_origin: Vec2::ZERO,
            touch_move_vec: Vec2::ZERO,
            touch_mode: false,
            dev_auto: std::env::var("ZERO_DEV_AUTO").is_ok(),
            auto_wait: 0.0,
        };
        // Hook de desarrollo: ZERO_DEV_SCREEN=title|missions|help|intro|briefing|playing|arsenal|boss|levelup|shop|zoneclear|victory|gameover
        // ZERO_DEV_ZONE=1..5 elige la zona para playing/boss/shop/zoneclear/victory.
        let dev_zone: usize = std::env::var("ZERO_DEV_ZONE")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .map(|v| v.clamp(1, ZONE_COUNT))
            .unwrap_or(1)
            - 1;
        if let Ok(dev) = std::env::var("ZERO_DEV_SCREEN") {
            match dev.as_str() {
                "missions" => {
                    game.screen = Screen::Missions;
                    game.mission_sel = dev_zone;
                }
                "intro" => game.screen = Screen::Intro(0),
                "help" => {
                    game.screen = Screen::Title;
                    game.show_help = true;
                }
                "briefing" => {
                    game.zone = dev_zone;
                    game.screen = Screen::Briefing(dev_zone);
                }
                "playing" => {
                    game.start_mission(dev_zone);
                    game.start_wave(1);
                }
                "arsenal" => {
                    game.start_mission(dev_zone);
                    game.start_wave(1);
                    game.wave_time_total = 999.0;
                    game.wave_time_left = 999.0;
                    game.player.armor = 0.35;
                    game.player.regen = 1.5;
                    game.player.max_hp = 160.0;
                    game.player.hp = 112.0;
                    game.player.level = 5;
                    game.player.xp_next = 9999.0;
                    game.scrap = 42.0;
                    game.player.weapons = vec![
                        WeaponKind::PulseRifle,
                        WeaponKind::Smg,
                        WeaponKind::Shotgun,
                        WeaponKind::Railgun,
                        WeaponKind::Minigun,
                        WeaponKind::PlasmaCannon,
                    ];
                    game.player.weapon_timers = vec![0.0; 6];
                    game.player.has_nova = true;
                    game.player.drones = 1;
                    for _ in 0..5 {
                        game.spawn_random_enemy(0.3);
                    }
                    for e in game.enemies.iter_mut() {
                        e.pos = vec2(
                            randf(PLAY_X0 + 120.0, PLAY_X1 - 120.0),
                            randf(PLAY_Y0 + 80.0, PLAY_Y1 - 80.0),
                        );
                    }
                }
                "boss" => {
                    game.start_mission(dev_zone);
                    let boss_wave = zone_total_waves(dev_zone);
                    game.start_wave(boss_wave);
                    game.pending_shop = false;
                    game.elapsed = 60.0;
                    game.enemies.clear();
                    game.scrap = 24.0;
                    game.player.level = 4;
                    game.player.max_hp = 140.0;
                    game.player.hp = 140.0;
                    game.player.damage_mult = 1.6;
                    game.player.projectiles = 1;
                    game.player.has_nova = true;
                    game.player.drones = 1;
                    game.player.weapons.push(WeaponKind::Smg);
                    game.player.weapon_timers.push(0.0);
                }
                "levelup" => {
                    game.start_mission(dev_zone);
                    game.start_wave(1);
                    game.wave_time_left = 999.0;
                    game.wave_time_total = 999.0;
                    game.player.level = 3;
                    game.pending_levels = 1;
                    let choices = game.roll_choices();
                    game.choices = choices;
                    game.screen = Screen::LevelUp;
                }
                "shop" => {
                    game.start_mission(dev_zone);
                    game.start_wave(1);
                    game.wave = 1;
                    game.elapsed = 20.0;
                    game.kills = 17;
                    game.scrap = 58.0;
                    game.player.level = 3;
                    game.player.hp = 86.0;
                    game.player.weapons.push(WeaponKind::Smg);
                    game.player.weapon_timers.push(0.0);
                    game.open_shop();
                }
                "zoneclear" => {
                    game.start_mission(dev_zone);
                    game.start_wave(1);
                    game.elapsed = 97.0;
                    game.kills = 214;
                    game.player.level = 8;
                    game.scrap = 42.0;
                    game.boss = None;
                    if dev_zone + 1 >= ZONE_COUNT {
                        // La última zona siempre termina en el final de campaña
                        game.elapsed = 197.0;
                        game.kills = 514;
                        game.player.level = 12;
                        game.wave = zone_total_waves(dev_zone);
                        game.screen = Screen::Victory;
                    } else {
                        game.screen = Screen::ZoneClear;
                    }
                }
                "victory" => {
                    game.start_mission(ZONE_COUNT - 1);
                    game.start_wave(1);
                    game.elapsed = 197.0;
                    game.kills = 514;
                    game.player.level = 12;
                    game.wave = zone_total_waves(ZONE_COUNT - 1);
                    game.boss = None;
                    game.screen = Screen::Victory;
                }
                "paused" => {
                    game.start_mission(dev_zone);
                    game.start_wave(1);
                    game.elapsed = 33.0;
                    game.kills = 12;
                    game.player.level = 3;
                    game.scrap = 14.0;
                    game.screen = Screen::Paused;
                }
                "touch" => {
                    game.start_mission(dev_zone);
                    game.start_wave(1);
                    game.touch_mode = true;
                    for _ in 0..4 {
                        game.spawn_random_enemy(0.4);
                    }
                }
                "gameover" => {
                    game.start_mission(dev_zone);
                    game.start_wave(1);
                    game.elapsed = 47.0;
                    game.kills = 64;
                    game.player.level = 4;
                    game.player.hp = 0.0;
                    game.screen = Screen::GameOver;
                }
                _ => {}
            }
        }
        // Hook de desarrollo: ZERO_DEV_UNLOCKED=1..5 fuerza misiones desbloqueadas.
        if let Ok(u) = std::env::var("ZERO_DEV_UNLOCKED") {
            if let Ok(v) = u.parse::<usize>() {
                game.unlocked = v.clamp(1, ZONE_COUNT);
            }
        }
        game
    }

    /// Limpia la partida y devuelve al jugador a su estado inicial.
    fn reset_run(&mut self) {
        self.player = Player::new();
        self.enemies.clear();
        self.boss = None;
        self.bullets.clear();
        self.ebullets.clear();
        self.pickups.clear();
        self.particles.clear();
        self.floaters.clear();
        self.novas.clear();
        self.elapsed = 0.0;
        self.kills = 0;
        self.next_id = 1;
        self.spawn_timer = 0.5;
        self.pending_levels = 0;
        self.pending_shop = false;
        self.choices.clear();
        self.shake = 0.0;
        self.wave = 0;
        self.wave_time_left = 0.0;
        self.wave_time_total = 0.0;
        self.scrap = 0.0;
        self.offers.clear();
        self.reroll_cost = 4;
        self.shop_msg.clear();
        self.shop_msg_timer = 0.0;
        self.banner.clear();
        self.banner_timer = 0.0;
        self.touch_move_id = None;
        self.touch_move_vec = Vec2::ZERO;
        self.touch_aim = None;
        self.touch_aim_id = None;
    }

    /// Equipamiento inicial para empezar una misión avanzada suelta.
    fn starter_kit(&mut self, zone: usize) {
        if zone == 0 {
            return;
        }
        let z = zone as f32;
        self.player.damage_mult += 0.12 * z;
        self.player.max_hp += 22.0 * z;
        self.player.hp = self.player.max_hp;
        self.player.armor = (0.05 * z).min(0.25);
        if zone >= 1 {
            self.player.weapons.push(WeaponKind::Smg);
        }
        if zone >= 2 {
            self.player.weapons.push(WeaponKind::Shotgun);
        }
        if zone >= 3 {
            self.player.weapons.push(WeaponKind::ArcCaster);
        }
        if zone >= 4 {
            self.player.weapons.push(WeaponKind::PlasmaCannon);
        }
        self.player.weapon_timers = vec![0.0; self.player.weapons.len()];
    }

    /// Empieza una misión nueva en la zona indicada (jugador desde cero) y
    /// muestra el informe de misión antes de desplegar.
    fn start_mission(&mut self, zone: usize) {
        self.reset_run();
        self.zone = zone.min(ZONE_COUNT - 1);
        self.starter_kit(self.zone);
        self.screen = Screen::Briefing(self.zone);
    }

    fn start_wave(&mut self, w: u32) {
        self.wave = w;
        self.auto_wait = 0.0;
        self.spawn_timer = 0.55;
        self.enemies.clear();
        self.boss = None;
        self.bullets.clear();
        self.ebullets.clear();
        self.pickups.clear();
        self.floaters.clear();
        self.novas.clear();
        self.offers.clear();
        self.pending_shop = false;
        self.choices.clear();
        let z = &ZONES[self.zone];
        let idx = (w.max(1) as usize - 1).min(z.taunts.len().saturating_sub(1));
        self.banner = z.taunts[idx].to_string();
        self.banner_timer = 3.6;
        if zone_is_boss_wave(self.zone, w) {
            self.wave_time_total = 0.0;
            self.wave_time_left = 0.0;
            self.spawn_boss();
        } else {
            let dur = zone_wave_duration(self.zone, w);
            self.wave_time_total = dur;
            self.wave_time_left = dur;
        }
        self.screen = Screen::Playing;
    }

    fn spawn_boss(&mut self) {
        let z = &ZONES[self.zone];
        let (hp, radius, ring, summon) = match z.boss_kind {
            BossKind::Nexus => (720.0, 46.0, 2.0, 4.0),
            BossKind::Athena => (820.0, 48.0, 1.6, 5.0),
            BossKind::Genesis => (860.0, 50.0, 2.0, 4.5),
            BossKind::Oblivion => (920.0, 44.0, 2.4, 6.0),
            BossKind::Eternum => (1280.0, 56.0, 1.8, 4.0),
        };
        self.boss = Some(Boss {
            kind: z.boss_kind,
            pos: vec2(W / 2.0, PLAY_Y0 + 150.0),
            hp,
            max_hp: hp,
            radius,
            ring_timer: ring,
            summon_timer: summon,
            pattern_timer: 0.0,
            spiral: 0.0,
            hit_flash: 0.0,
            rotation: 0.0,
        });
        self.shake = 0.55;
    }

    /// Jefe derrotado: botín, desbloqueo de la siguiente misión y pantalla
    /// de zona completada (o final de la campaña).
    fn on_mission_complete(&mut self) {
        self.scrap += 28.0 + self.zone as f32 * 10.0;
        self.enemies.clear();
        self.ebullets.clear();
        self.bullets.clear();
        self.pickups.clear();
        self.floaters.clear();
        self.novas.clear();
        self.choices.clear();
        self.pending_levels = 0;
        self.pending_shop = false;
        let next = (self.zone + 2).min(ZONE_COUNT);
        if next > self.unlocked {
            self.unlocked = next;
            save_progress(self.unlocked);
        }
        if self.zone + 1 >= ZONE_COUNT {
            self.screen = Screen::Victory;
        } else {
            self.screen = Screen::ZoneClear;
        }
    }

    /// Avanza a la siguiente zona conservando el equipamiento de ZERO.
    fn next_zone(&mut self) {
        if self.zone + 1 < ZONE_COUNT {
            self.zone += 1;
            self.player.hp = (self.player.hp + self.player.max_hp * 0.25).min(self.player.max_hp);
            self.banner.clear();
            self.banner_timer = 0.0;
            self.screen = Screen::Briefing(self.zone);
        }
    }

    fn finish_wave(&mut self) {
        let collected: Vec<Pickup> = self.pickups.drain(..).collect();
        let mut xp_gain = 0.0f32;
        for pk in collected {
            match pk.kind {
                PickupKind::Xp { xp, scrap } => {
                    self.scrap += scrap;
                    xp_gain += xp;
                }
                PickupKind::Med(v) => {
                    self.player.hp = (self.player.hp + v).min(self.player.max_hp);
                }
            }
        }
        self.enemies.clear();
        self.ebullets.clear();
        self.bullets.clear();
        self.pickups.clear();
        self.novas.clear();
        if xp_gain > 0.0 {
            self.add_xp(xp_gain);
        }
        // Bono de oleada superada: asegura chatarra para la tienda
        self.scrap += 10.0 + self.zone as f32 * 4.0 + (self.wave.saturating_sub(1)) as f32 * 3.0;
        // Las mejoras de nivel se eligen entre oleadas, nunca en mitad del combate.
        if self.pending_levels > 0 {
            self.pending_shop = true;
            let choices = self.roll_choices();
            self.choices = choices;
            self.screen = Screen::LevelUp;
        } else {
            self.open_shop();
        }
    }

    fn open_shop(&mut self) {
        self.enemies.clear();
        self.ebullets.clear();
        self.bullets.clear();
        self.pickups.clear();
        self.novas.clear();
        self.floaters.clear();
        self.choices.clear();
        let offers = self.make_offers();
        self.offers = offers;
        self.reroll_cost = 4;
        self.shop_msg.clear();
        self.shop_msg_timer = 0.0;
        self.pending_shop = false;
        self.auto_wait = 0.0;
        self.screen = Screen::Shop;
    }

    fn make_offers(&self) -> Vec<Offer> {
        let mut pool: Vec<OfferKind> = vec![
            OfferKind::Weapon(WeaponKind::PulseRifle),
            OfferKind::Weapon(WeaponKind::Smg),
            OfferKind::Weapon(WeaponKind::Shotgun),
            OfferKind::Weapon(WeaponKind::Railgun),
            OfferKind::Weapon(WeaponKind::Minigun),
            OfferKind::Weapon(WeaponKind::Flamethrower),
            OfferKind::Weapon(WeaponKind::ArcCaster),
            OfferKind::Weapon(WeaponKind::PlasmaCannon),
            OfferKind::Item(ShopItem::Servo),
            OfferKind::Item(ShopItem::Armor),
            OfferKind::Item(ShopItem::HeavyArmor),
            OfferKind::Item(ShopItem::ShieldCore),
            OfferKind::Item(ShopItem::NanoRepair),
            OfferKind::Item(ShopItem::Motor),
            OfferKind::Item(ShopItem::Magnet),
            OfferKind::Item(ShopItem::Condenser),
            OfferKind::Item(ShopItem::CritCore),
            OfferKind::Item(ShopItem::Drone),
            OfferKind::Item(ShopItem::Nova),
            OfferKind::Item(ShopItem::Stabilizer),
            OfferKind::Item(ShopItem::Piercing),
        ];
        if self.player.drones >= 3 {
            pool.retain(|k| !matches!(k, OfferKind::Item(ShopItem::Drone)));
        }
        if self.player.pierce >= 5 {
            pool.retain(|k| !matches!(k, OfferKind::Item(ShopItem::Piercing)));
        }
        let mut out = Vec::with_capacity(4);
        while out.len() < 4 && !pool.is_empty() {
            let i = randi(pool.len());
            let kind = pool.swap_remove(i);
            out.push(Offer {
                kind,
                price: kind.price(),
                sold: false,
            });
        }
        out
    }

    fn try_buy_offer(&mut self, idx: usize) {
        let Some(&offer) = self.offers.get(idx) else {
            return;
        };
        if offer.sold {
            self.shop_msg = "Ese objeto ya está vendido.".to_string();
            self.shop_msg_timer = 1.2;
            return;
        }
        if self.scrap + 0.001 < offer.price as f32 {
            self.shop_msg = "CHATARRA INSUFICIENTE".to_string();
            self.shop_msg_timer = 1.4;
            return;
        }
        match offer.kind {
            OfferKind::Weapon(w) => {
                if self.player.weapons.len() >= 6 {
                    self.shop_msg = "ARNÉS COMPLETO (máx. 6 armas)".to_string();
                    self.shop_msg_timer = 1.4;
                    return;
                }
                self.scrap -= offer.price as f32;
                self.player.weapons.push(w);
                self.player.weapon_timers.push(0.0);
                self.offers[idx].sold = true;
                self.shop_msg = format!("Arma equipada: {}", w.name());
                self.shop_msg_timer = 1.4;
            }
            OfferKind::Item(it) => {
                self.scrap -= offer.price as f32;
                it.apply(&mut self.player);
                self.offers[idx].sold = true;
                self.shop_msg = format!("Objeto aplicado: {}", it.name());
                self.shop_msg_timer = 1.4;
            }
        }
    }

    fn reroll_shop(&mut self) {
        if self.scrap + 0.001 < self.reroll_cost as f32 {
            self.shop_msg = "CHATARRA INSUFICIENTE PARA REROLL".to_string();
            self.shop_msg_timer = 1.4;
            return;
        }
        self.scrap -= self.reroll_cost as f32;
        self.reroll_cost += 2;
        let offers = self.make_offers();
        self.offers = offers;
        self.shop_msg = "Tienda renovada.".to_string();
        self.shop_msg_timer = 1.0;
    }

    // -----------------------------------------------------------------------
    // Update
    // -----------------------------------------------------------------------

    /// Posición del puntero en coordenadas virtuales: toque activo o ratón.
    fn pointer(&self) -> Vec2 {
        if self.screen != Screen::Playing {
            // En menús y tiendas, prioriza el dedo que acaba de tocar: si hay
            // varios dedos en pantalla, el botón debe responder al toque nuevo.
            for t in touches().iter().rev() {
                if t.phase == TouchPhase::Started {
                    return to_virtual(t.position.x, t.position.y);
                }
            }
            if let Some(p) = self.touch_pointer {
                return p;
            }
        }
        if let Some(p) = self.touch_aim {
            return p;
        }
        mouse_virtual()
    }

    /// Lee los toques de la pantalla: joystick de movimiento (mitad izquierda)
    /// y punto de apuntado (mitad derecha). El dedo del joystick nunca se usa
    /// como mira, aunque cruce el centro de la pantalla.
    fn poll_touch(&mut self) {
        let list = touches();
        if !list.is_empty() {
            self.touch_mode = true;
        }
        let mut latest: Option<Vec2> = None;
        let mut right: Option<(u64, Vec2)> = None;
        let mut left_pick: Option<(u64, Vec2, bool)> = None; // (id, pos, es Started)
        let mut move_pos: Option<Vec2> = None;
        for t in &list {
            let active = matches!(
                t.phase,
                TouchPhase::Started | TouchPhase::Moved | TouchPhase::Stationary
            );
            if !active {
                continue;
            }
            let is_started = t.phase == TouchPhase::Started;
            let p = to_virtual(t.position.x, t.position.y);
            latest = Some(p);
            // El dedo que sostiene el joystick es solo para moverse.
            if Some(t.id) == self.touch_move_id {
                move_pos = Some(p);
                continue;
            }
            // El dedo que ya estaba apuntando sigue siendo la mira.
            if Some(t.id) == self.touch_aim_id {
                right = Some((t.id, p));
                continue;
            }
            if p.x >= W * 0.5 {
                if right.is_none() || is_started {
                    right = Some((t.id, p));
                }
            } else if self.touch_move_id.is_none() || is_started {
                // Candidato a joystick (solo se adopta si no hay uno activo).
                let better = match left_pick {
                    None => true,
                    Some((_, _, prev_started)) => is_started && !prev_started,
                };
                if better {
                    left_pick = Some((t.id, p, is_started));
                }
            }
        }
        self.touch_pointer = latest;
        if self.touch_move_id.is_none() {
            if let Some((id, p, _)) = left_pick {
                // Solo se adopta como joystick mientras se juega
                if self.screen == Screen::Playing {
                    self.touch_move_id = Some(id);
                    self.touch_move_origin = p;
                    self.touch_move_vec = Vec2::ZERO;
                    move_pos = Some(p);
                }
            }
        }
        if let Some((id, p)) = right {
            self.touch_aim_id = Some(id);
            self.touch_aim = Some(p);
        } else {
            self.touch_aim_id = None;
            self.touch_aim = None;
        }
        if let Some(p) = move_pos {
            let d = p - self.touch_move_origin;
            let len = d.length();
            let max_r = 62.0;
            let v = if len > max_r { d * (max_r / len) } else { d };
            self.touch_move_vec = v / max_r;
        } else if self.touch_move_id.is_some() {
            // El dedo del joystick se levantó
            self.touch_move_id = None;
            self.touch_move_vec = Vec2::ZERO;
        }
    }

    fn update(&mut self, dt: f32) {
        self.poll_touch();
        self.missions_msg_timer = (self.missions_msg_timer - dt).max(0.0);
        self.banner_timer = (self.banner_timer - dt).max(0.0);
        // Sincroniza el progreso restaurado desde el navegador (localStorage)
        let stored = UNLOCKED_STORE.load(Ordering::SeqCst) as usize;
        if stored > self.unlocked {
            self.unlocked = stored.min(ZONE_COUNT);
        }
        // En vertical (móvil) la partida se pausa hasta girar el teléfono
        let portrait = PORTRAIT_STORE.load(Ordering::SeqCst);
        if portrait && self.screen == Screen::Playing {
            self.screen = Screen::Paused;
        }
        match self.screen {
            Screen::Title => {
                if self.show_bye {
                    if tap_pressed()
                        || is_key_pressed(KeyCode::Escape)
                        || is_key_pressed(KeyCode::Enter)
                        || is_key_pressed(KeyCode::Space)
                    {
                        self.show_bye = false;
                        self.menu_sel = 0;
                    }
                } else if self.show_help {
                    if is_key_pressed(KeyCode::Escape)
                        || is_key_pressed(KeyCode::Enter)
                        || is_key_pressed(KeyCode::Space)
                        || tap_pressed()
                    {
                        self.show_help = false;
                    }
                } else {
                    const N: usize = 4;
                    if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
                        self.menu_sel = (self.menu_sel + N - 1) % N;
                    }
                    if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
                        self.menu_sel = (self.menu_sel + 1) % N;
                    }
                    let mp = self.pointer();
                    let mut clicked: Option<usize> = None;
                    for i in 0..N {
                        let (x, y, w, h) = title_button_rect(i);
                        if in_rect(mp.x, mp.y, x, y, w, h) && tap_pressed() {
                            clicked = Some(i);
                        }
                    }
                    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                        clicked = Some(self.menu_sel);
                    }
                    if let Some(i) = clicked {
                        match i {
                            0 => {
                                self.screen = Screen::Intro(0);
                            }
                            1 => {
                                self.mission_sel = self.unlocked.saturating_sub(1).min(ZONE_COUNT - 1);
                                self.missions_msg.clear();
                                self.missions_msg_timer = 0.0;
                                self.screen = Screen::Missions;
                            }
                            2 => self.show_help = true,
                            _ => {
                                #[cfg(not(target_arch = "wasm32"))]
                                std::process::exit(0);
                                #[cfg(target_arch = "wasm32")]
                                {
                                    self.show_bye = true;
                                }
                            }
                        }
                    }
                }
            }
            Screen::Missions => {
                let mut start: Option<usize> = None;
                let mut back = false;
                if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                    self.mission_sel = (self.mission_sel + ZONE_COUNT - 1) % ZONE_COUNT;
                }
                if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                    self.mission_sel = (self.mission_sel + 1) % ZONE_COUNT;
                }
                if is_key_pressed(KeyCode::Escape) {
                    back = true;
                }
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    start = Some(self.mission_sel);
                }
                for k in 0..ZONE_COUNT {
                    let key = match k {
                        0 => KeyCode::Key1,
                        1 => KeyCode::Key2,
                        2 => KeyCode::Key3,
                        3 => KeyCode::Key4,
                        _ => KeyCode::Key5,
                    };
                    if is_key_pressed(key) {
                        start = Some(k);
                    }
                }
                if tap_pressed() {
                    let mp = self.pointer();
                    let (bx, by, bw, bh) = mission_back_rect();
                    if in_rect(mp.x, mp.y, bx, by, bw, bh) {
                        back = true;
                    } else {
                        for i in 0..ZONE_COUNT {
                            let (x, y, w, h) = mission_card_rect(i);
                            if in_rect(mp.x, mp.y, x, y, w, h) {
                                start = Some(i);
                                break;
                            }
                        }
                    }
                }
                if let Some(i) = start {
                    if i < self.unlocked {
                        self.start_mission(i);
                    } else {
                        self.mission_sel = i;
                        self.missions_msg = format!(
                            "MISIÓN BLOQUEADA · COMPLETA {} PARA DESBLOQUEARLA",
                            ZONES[i - 1].code
                        );
                        self.missions_msg_timer = 1.8;
                    }
                }
                if back {
                    self.menu_sel = 0;
                    self.screen = Screen::Title;
                }
            }
            Screen::Intro(i) => {
                if is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                    || tap_pressed()
                {
                    if i + 1 < INTRO_PAGES.len() {
                        self.screen = Screen::Intro(i + 1);
                    } else {
                        self.start_mission(0);
                    }
                } else if is_key_pressed(KeyCode::Escape) {
                    self.start_mission(0);
                }
            }
            Screen::Briefing(_) => {
                if is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                    || tap_pressed()
                {
                    self.start_wave(1);
                } else if is_key_pressed(KeyCode::Escape) {
                    self.menu_sel = 0;
                    self.screen = Screen::Title;
                }
            }
            Screen::Playing => {
                if is_key_pressed(KeyCode::Escape) {
                    self.screen = Screen::Paused;
                } else if self.touch_mode && touch_started_at_rect(pause_touch_rect()) {
                    self.screen = Screen::Paused;
                } else {
                    self.update_playing(dt);
                }
            }
            Screen::Paused => {
                let mut action: Option<usize> = None;
                if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Enter) {
                    action = Some(0);
                } else if is_key_pressed(KeyCode::R) {
                    action = Some(1);
                } else if tap_pressed() {
                    let mp = self.pointer();
                    for i in 0..3 {
                        let (x, y, w, h) = pause_button_rect(i);
                        if in_rect(mp.x, mp.y, x, y, w, h) {
                            action = Some(i);
                            break;
                        }
                    }
                }
                match action {
                    Some(0) if !portrait => self.screen = Screen::Playing,
                    Some(1) => {
                        // Reiniciar misión: mismo estado inicial de la zona
                        self.start_mission(self.zone);
                        self.start_wave(1);
                    }
                    Some(2) => {
                        self.start_mission(self.zone);
                        self.screen = Screen::Title;
                        self.menu_sel = 0;
                        self.show_help = false;
                    }
                    _ => {}
                }
            }
            Screen::LevelUp => {
                let mut picked: Option<usize> = None;
                if is_key_pressed(KeyCode::Key1) {
                    picked = Some(0);
                } else if is_key_pressed(KeyCode::Key2) {
                    picked = Some(1);
                } else if is_key_pressed(KeyCode::Key3) {
                    picked = Some(2);
                } else if tap_pressed() {
                    let mp = self.pointer();
                    for i in 0..self.choices.len() {
                        let (x, y, w, h) = card_rect(i);
                        if in_rect(mp.x, mp.y, x, y, w, h) {
                            picked = Some(i);
                            break;
                        }
                    }
                }
                if self.dev_auto {
                    self.auto_wait += dt;
                    if self.auto_wait >= 0.45 && !self.choices.is_empty() {
                        picked = Some(0);
                        self.auto_wait = 0.0;
                    }
                }
                if let Some(i) = picked {
                    self.choose_upgrade(i);
                }
            }
            Screen::Shop => {
                self.shop_msg_timer = (self.shop_msg_timer - dt).max(0.0);
                let mut buy: Option<usize> = None;
                let mut do_reroll = false;
                let mut next_wave = false;
                if is_key_pressed(KeyCode::Key1) {
                    buy = Some(0);
                } else if is_key_pressed(KeyCode::Key2) {
                    buy = Some(1);
                } else if is_key_pressed(KeyCode::Key3) {
                    buy = Some(2);
                } else if is_key_pressed(KeyCode::Key4) {
                    buy = Some(3);
                } else if is_key_pressed(KeyCode::R) {
                    do_reroll = true;
                } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    next_wave = true;
                } else if tap_pressed() {
                    let mp = self.pointer();
                    let (mx, my) = (mp.x, mp.y);
                    for i in 0..self.offers.len() {
                        let (x, y, w, h) = shop_card_rect(i);
                        if in_rect(mx, my, x, y, w, h) {
                            buy = Some(i);
                            break;
                        }
                    }
                    if buy.is_none() {
                        let (rr, nx) = shop_button_rects();
                        if in_rect(mx, my, rr.0, rr.1, rr.2, rr.3) {
                            do_reroll = true;
                        } else if in_rect(mx, my, nx.0, nx.1, nx.2, nx.3) {
                            next_wave = true;
                        }
                    }
                }
                if self.dev_auto {
                    self.auto_wait += dt;
                    if self.auto_wait >= 0.7 {
                        self.auto_wait = 0.0;
                        if let Some(i) = self.offers.iter().position(|o| {
                            !o.sold && (o.price as f32) <= self.scrap + 0.001
                        }) {
                            buy = Some(i);
                        } else {
                            next_wave = true;
                        }
                    }
                }
                if let Some(i) = buy {
                    self.try_buy_offer(i);
                }
                if do_reroll {
                    self.reroll_shop();
                }
                if next_wave {
                    self.start_wave(self.wave + 1);
                }
            }
            Screen::ZoneClear => {
                if is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                    || tap_pressed()
                {
                    self.next_zone();
                } else if is_key_pressed(KeyCode::Escape) {
                    self.menu_sel = 0;
                    self.screen = Screen::Title;
                }
            }
            Screen::GameOver => {
                if is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                    || tap_pressed()
                {
                    self.start_mission(self.zone);
                    self.start_wave(1);
                } else if is_key_pressed(KeyCode::Escape) {
                    self.menu_sel = 0;
                    self.show_help = false;
                    self.screen = Screen::Title;
                }
            }
            Screen::Victory => {
                if is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                    || is_key_pressed(KeyCode::Escape)
                    || tap_pressed()
                {
                    self.menu_sel = 0;
                    self.show_help = false;
                    self.screen = Screen::Title;
                }
            }
        }
        let hide_cursor = self.screen == Screen::Playing;
        if hide_cursor != self.cursor_hidden {
            self.cursor_hidden = hide_cursor;
            macroquad::miniquad::window::show_mouse(!hide_cursor);
        }
    }

    fn choose_upgrade(&mut self, idx: usize) {
        let Some(&kind) = self.choices.get(idx) else {
            return;
        };
        kind.apply(&mut self.player);
        self.pending_levels = self.pending_levels.saturating_sub(1);
        if self.pending_levels > 0 {
            let choices = self.roll_choices();
            self.choices = choices;
        } else if self.pending_shop {
            self.open_shop();
        } else {
            self.choices.clear();
            self.screen = Screen::Playing;
        }
    }

    fn roll_choices(&self) -> Vec<UpgradeKind> {
        use UpgradeKind::*;
        let p = &self.player;
        let mut pool = vec![
            Damage,
            FireRate,
            MoveSpeed,
            MaxHp,
            Crit,
            Dash,
            Pickup,
            BulletSpeed,
            Heal,
        ];
        if p.projectiles < 6 {
            pool.push(Multishot);
        }
        if p.pierce < 5 {
            pool.push(Pierce);
        }
        if p.bullet_size < 2.0 {
            pool.push(BulletSize);
        }
        if !p.has_nova {
            pool.push(Nova);
        }
        if p.drones < 3 {
            pool.push(Drone);
        }
        let mut picks = Vec::with_capacity(3);
        while picks.len() < 3 && !pool.is_empty() {
            let i = randi(pool.len());
            picks.push(pool.swap_remove(i));
        }
        picks
    }

    fn add_xp(&mut self, amount: f32) {
        self.player.xp += amount;
        while self.player.xp >= self.player.xp_next {
            self.player.xp -= self.player.xp_next;
            self.player.level += 1;
            self.player.xp_next = xp_for_level(self.player.level);
            self.pending_levels += 1;
            self.player.hp = (self.player.hp + 8.0).min(self.player.max_hp);
        }
    }

    fn drone_positions(&self) -> Vec<Vec2> {
        let count = self.player.drones;
        if count == 0 {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(count as usize);
        for i in 0..count {
            let ang = self.player.drone_angle + i as f32 * TAU / count as f32;
            out.push(self.player.pos + vec2(ang.cos(), ang.sin()) * 78.0);
        }
        out
    }

    fn damage_player(&mut self, amount: f32) {
        if self.player.invuln > 0.0 || self.screen != Screen::Playing {
            return;
        }
        self.player.hp -= amount * (1.0 - self.player.armor.clamp(0.0, 0.75));
        self.player.invuln = 0.65;
        self.player.hit_flash = 1.0;
        self.shake = self.shake.max(0.4);
        let ppos = self.player.pos;
        for _ in 0..12 {
            let ang = randf(0.0, TAU);
            let sp = randf(50.0, 220.0);
            let life = randf(0.2, 0.45);
            self.particles.push(Particle {
                pos: ppos,
                vel: vec2(ang.cos(), ang.sin()) * sp,
                life,
                max_life: life,
                radius: randf(2.0, 4.0),
                color: alpha(red(), 0.9),
            });
        }
        if self.player.hp <= 0.0 {
            self.player.hp = 0.0;
            self.shake = 0.8;
            self.screen = Screen::GameOver;
        }
    }

    fn spawn_random_enemy(&mut self, progress: f32) {
        let kind = pick_weighted(zone_enemy_mix(self.zone, self.wave));
        let edge = randi(4);
        let pos = match edge {
            0 => vec2(randf(PLAY_X0, PLAY_X1), PLAY_Y0 - 26.0),
            1 => vec2(randf(PLAY_X0, PLAY_X1), PLAY_Y1 + 26.0),
            2 => vec2(PLAY_X0 - 26.0, randf(PLAY_Y0, PLAY_Y1)),
            _ => vec2(PLAY_X1 + 26.0, randf(PLAY_Y0, PLAY_Y1)),
        };
        let e = self.make_enemy(kind, pos, progress);
        self.enemies.push(e);
    }

    /// Construye un enemigo del tipo indicado con estadísticas escaladas por
    /// progreso y zona. La chatarra (moneda) y la XP van por separado.
    fn make_enemy(&mut self, kind: EnemyKind, pos: Vec2, progress: f32) -> Enemy {
        let hp_mult = (1.0 + progress * 0.9) * (1.0 + self.zone as f32 * 0.35);
        let spd = 1.0 + progress * 0.10 + self.zone as f32 * 0.025;
        let (hp, speed, radius, damage, xp, scrap, shoot_timer) = match kind {
            EnemyKind::Drone => (16.0, randf(92.0, 118.0), 12.0, 8.0, 3, 2, 0.0),
            EnemyKind::Sentinel => (54.0, 52.0, 18.0, 15.0, 6, 5, 0.0),
            EnemyKind::Shooter => (28.0, 66.0, 14.0, 9.0, 5, 3, randf(1.5, 2.5)),
            EnemyKind::Kamikaze => (14.0, randf(150.0, 176.0), 11.0, 20.0, 4, 2, 0.0),
            EnemyKind::Sniper => (34.0, 58.0, 14.0, 14.0, 6, 5, randf(2.2, 3.0)),
            EnemyKind::Splitter => (42.0, 68.0, 19.0, 12.0, 7, 4, 0.0),
        };
        let hp = hp * hp_mult;
        let e = Enemy {
            id: self.next_id,
            kind,
            pos,
            hp,
            max_hp: hp,
            radius,
            speed: speed * spd,
            damage,
            xp,
            scrap,
            shoot_timer: if shoot_timer > 0.0 {
                shoot_timer * randf(0.7, 1.1)
            } else {
                0.0
            },
            hit_flash: 0.0,
            wobble: randf(0.0, TAU),
        };
        self.next_id += 1;
        e
    }

    fn update_playing(&mut self, dt: f32) {
        self.elapsed += dt;
        self.shake = (self.shake - dt * 2.1).max(0.0);

        // Temporizador de oleada (la oleada final de cada zona es su jefe)
        if !zone_is_boss_wave(self.zone, self.wave) {
            self.wave_time_left -= dt;
            if self.wave_time_left <= 0.0 {
                self.wave_time_left = 0.0;
                self.finish_wave();
                return;
            }
        }

        // Temporizadores del jugador
        {
            let p = &mut self.player;
            p.invuln = (p.invuln - dt).max(0.0);
            p.dash_cd = (p.dash_cd - dt).max(0.0);
            p.hit_flash = (p.hit_flash - dt * 4.0).max(0.0);
            p.muzzle_flash = (p.muzzle_flash - dt).max(0.0);
            p.drone_tick -= dt;
            for t in p.weapon_timers.iter_mut() {
                *t -= dt;
            }
            // Nanoreparación: regenera integridad con el tiempo
            if p.regen > 0.0 && p.hp > 0.0 && p.hp < p.max_hp {
                p.hp = (p.hp + p.regen * dt).min(p.max_hp);
            }
        }

        // Movimiento
        let mut dir = Vec2::ZERO;
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            dir.x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            dir.x += 1.0;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            dir.y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            dir.y += 1.0;
        }
        if dir.length_squared() > 0.0 {
            dir = dir.normalize();
        }
        // Joystick táctil (mitad izquierda de la pantalla)
        if self.touch_move_vec.length() > 0.15 {
            dir = self.touch_move_vec.normalize();
        }

        // Modo de desarrollo ZERO_DEV_AUTO: busca chatarra y luego orbita el centro
        if self.dev_auto {
            let ppos = self.player.pos;
            let mut best_dist = 320.0f32;
            let mut auto_dir = Vec2::ZERO;
            for pk in &self.pickups {
                let d = pk.pos - ppos;
                let dist = d.length();
                if dist > 1.0 && dist < best_dist {
                    best_dist = dist;
                    auto_dir = d / dist;
                }
            }
            if auto_dir == Vec2::ZERO {
                let center = vec2(W / 2.0, (PLAY_Y0 + PLAY_Y1) / 2.0);
                let a = self.elapsed * 0.8;
                let orbit = center + vec2(a.cos() * 260.0, a.sin() * 150.0);
                let d = orbit - ppos;
                if d.length() > 10.0 {
                    auto_dir = d.normalize();
                }
            }
            if auto_dir != Vec2::ZERO {
                dir = auto_dir;
            }
        }

        // Dash con SHIFT
        if (is_key_pressed(KeyCode::LeftShift) || is_key_pressed(KeyCode::RightShift))
            && self.player.dash_cd <= 0.0
        {
            self.player.dash_dir = if dir.length_squared() > 0.0 {
                dir
            } else {
                self.player.facing
            };
            self.player.dash_timer = 0.16;
            self.player.dash_cd = self.player.dash_cd_max;
            self.player.invuln = self.player.invuln.max(0.26);
        }
        if self.player.dash_timer > 0.0 {
            self.player.dash_timer -= dt;
            let ddir = self.player.dash_dir;
            self.player.pos += ddir * 980.0 * dt;
            self.player.walk_phase += dt * 16.0;
            for _ in 0..2 {
                let life = randf(0.18, 0.32);
                self.particles.push(Particle {
                    pos: self.player.pos + vec2(randf(-6.0, 6.0), randf(-6.0, 6.0)),
                    vel: -ddir * randf(20.0, 70.0)
                        + vec2(randf(-25.0, 25.0), randf(-25.0, 25.0)),
                    life,
                    max_life: life,
                    radius: randf(2.5, 5.0),
                    color: alpha(cyan(), 0.8),
                });
            }
        } else {
            let speed = self.player.speed;
            self.player.pos += dir * speed * dt;
            if dir.length_squared() > 0.0 {
                self.player.walk_phase += dt * 11.0;
            }
        }
        let radius = self.player.radius;
        self.player.pos.x = self.player.pos.x.clamp(PLAY_X0 + radius, PLAY_X1 - radius);
        self.player.pos.y = self.player.pos.y.clamp(PLAY_Y0 + radius, PLAY_Y1 - radius);

        // Apuntado: táctil (mitad derecha apunta; si solo usas el joystick
        // izquierdo, ZERO apunta automáticamente al enemigo más cercano).
        // Con ratón, apunta al cursor.
        let mut touch_wants_lock = false;
        if let Some(p) = self.touch_aim {
            let v = p - self.player.pos;
            if v.length_squared() > 16.0 {
                self.player.facing = v.normalize();
            }
        } else if self.touch_mode {
            touch_wants_lock = true;
        } else {
            let v = mouse_virtual() - self.player.pos;
            if v.length_squared() > 16.0 {
                self.player.facing = v.normalize();
            }
        }
        // Modo de desarrollo (o apuntado automático táctil): apuntar al
        // enemigo o jefe más cercano.
        if self.dev_auto || touch_wants_lock {
            let ppos = self.player.pos;
            let mut best = f32::MAX;
            let mut target: Option<Vec2> = None;
            for e in &self.enemies {
                if e.hp > 0.0 {
                    let d = e.pos.distance_squared(ppos);
                    if d < best {
                        best = d;
                        target = Some(e.pos);
                    }
                }
            }
            if let Some(b) = &self.boss {
                if b.hp > 0.0 {
                    let d = b.pos.distance_squared(ppos);
                    if d < best {
                        target = Some(b.pos);
                    }
                }
            }
            if let Some(t) = target {
                let v = t - ppos;
                if v.length_squared() > 1.0 {
                    self.player.facing = v.normalize();
                }
            } else {
                let tv = self.touch_move_vec;
                if tv.length_squared() > 0.03 {
                    self.player.facing = tv.normalize();
                }
            }
        }

        // Disparo: automático por defecto (apunta con el ratón); F alterna AUTO / MANUAL.
        // En manual se dispara con clic izquierdo, ESPACIO o J.
        if is_key_pressed(KeyCode::F) {
            self.autofire = !self.autofire;
            let msg = if self.autofire { "DISPARO AUTO" } else { "DISPARO MANUAL" };
            let col = if self.autofire { cyan() } else { orange() };
            self.floaters.push(Floater {
                pos: self.player.pos + vec2(0.0, -34.0),
                text: msg.to_string(),
                life: 0.9,
                max_life: 0.9,
                color: col,
                size: 17.0,
            });
        }
        let shoot_held = self.autofire
            || is_mouse_button_down(MouseButton::Left)
            || is_key_down(KeyCode::Space)
            || is_key_down(KeyCode::J)
            || self.dev_auto;
        if shoot_held {
            let ppos = self.player.pos;
            let base_angle = self.player.facing.y.atan2(self.player.facing.x);
            let n_weapons = self.player.weapons.len();
            for wi in 0..n_weapons {
                if self.player.weapon_timers[wi] > 0.0 {
                    continue;
                }
                let w = self.player.weapons[wi];
                self.player.weapon_timers[wi] =
                    w.cd() / self.player.fire_rate_mult.max(0.15);
                self.player.muzzle_flash = 0.07;
                let pellets = w.pellets() + self.player.projectiles.saturating_sub(1);
                let base_dmg = w.damage() * self.player.damage_mult;
                let crit_chance = self.player.crit;
                let speed = w.speed() * self.player.bullet_speed_mult;
                let bradius = w.radius() * self.player.bullet_size;
                let pierce = w.pierce() + self.player.pierce;
                let spawn_off = self.player.radius + 12.0;
                for pi in 0..pellets {
                    let off = (pi as f32 - (pellets as f32 - 1.0) / 2.0) * w.pellet_spread();
                    let ang = base_angle + off + randf(-w.jitter(), w.jitter());
                    let d = vec2(ang.cos(), ang.sin());
                    let crit = randf(0.0, 1.0) < crit_chance;
                    let dmg = if crit { base_dmg * 2.0 } else { base_dmg };
                    self.bullets.push(Bullet {
                        pos: ppos + d * spawn_off,
                        vel: d * speed,
                        damage: dmg,
                        radius: if crit { bradius * 1.15 } else { bradius },
                        life: w.life(),
                        pierce,
                        explode: w.explode_radius(),
                        crit,
                        hit_ids: Vec::new(),
                        color: if crit { yellow() } else { w.color() },
                    });
                }
                if w == WeaponKind::Railgun {
                    self.shake = self.shake.max(0.16);
                }
            }
        }

        // Onda Nova
        if self.player.has_nova {
            self.player.nova_timer -= dt;
            if self.player.nova_timer <= 0.0 {
                self.player.nova_timer = self.player.nova_cd;
                let nova_radius = 140.0;
                let dmg = 22.0 * self.player.damage_mult;
                self.novas.push(NovaFx {
                    pos: self.player.pos,
                    age: 0.0,
                    max_age: 0.38,
                    max_radius: nova_radius,
                    color: cyan(),
                });
                let ppos = self.player.pos;
                for e in self.enemies.iter_mut() {
                    if e.hp > 0.0 && e.pos.distance(ppos) < nova_radius + e.radius {
                        e.hp -= dmg;
                        e.hit_flash = 1.0;
                    }
                }
                if let Some(b) = self.boss.as_mut() {
                    if b.hp > 0.0 && b.pos.distance(ppos) < nova_radius + b.radius {
                        b.hp -= dmg;
                        b.hit_flash = 1.0;
                    }
                }
            }
        }

        // Drones orbitales
        if self.player.drones > 0 {
            self.player.drone_angle = (self.player.drone_angle + dt * 2.4) % TAU;
            let dpos = self.drone_positions();
            if randf(0.0, 1.0) < 0.35 {
                if let Some(&dp) = dpos.first() {
                    self.particles.push(Particle {
                        pos: dp,
                        vel: vec2(randf(-15.0, 15.0), randf(-15.0, 15.0)),
                        life: 0.25,
                        max_life: 0.25,
                        radius: 2.0,
                        color: alpha(cyan(), 0.5),
                    });
                }
            }
            if self.player.drone_tick <= 0.0 {
                self.player.drone_tick = 0.22;
                let dmg = 9.0 * self.player.damage_mult;
                for dp in &dpos {
                    for e in self.enemies.iter_mut() {
                        if e.hp > 0.0 && e.pos.distance(*dp) < e.radius + 16.0 {
                            e.hp -= dmg;
                            e.hit_flash = 1.0;
                        }
                    }
                    if let Some(b) = self.boss.as_mut() {
                        if b.hp > 0.0 && b.pos.distance(*dp) < b.radius + 16.0 {
                            b.hp -= dmg;
                            b.hit_flash = 1.0;
                        }
                    }
                }
            }
        }

        // Aparición de enemigos
        if zone_is_boss_wave(self.zone, self.wave) {
            self.spawn_timer -= dt;
            if self.spawn_timer <= 0.0 {
                self.spawn_timer = 3.4;
                if self.enemies.len() < 60 {
                    self.spawn_random_enemy(0.85);
                    if randf(0.0, 1.0) < 0.4 {
                        self.spawn_random_enemy(0.85);
                    }
                }
            }
        } else {
            self.spawn_timer -= dt;
            if self.spawn_timer <= 0.0 {
                let wave_progress =
                    1.0 - (self.wave_time_left / self.wave_time_total.max(0.01));
                let progress = ((self.wave.saturating_sub(1)) as f32 + wave_progress)
                    / zone_total_waves(self.zone) as f32;
                self.spawn_timer = (0.9 - wave_progress * 0.42
                    - self.wave.saturating_sub(1) as f32 * 0.05)
                    .max(0.24)
                    * randf(0.85, 1.15);
                let extra = randf(0.0, 1.0)
                    < 0.12 + wave_progress * 0.32 + self.wave.saturating_sub(1) as f32 * 0.08;
                if self.enemies.len() < 200 {
                    self.spawn_random_enemy(progress);
                    if extra && self.enemies.len() < 200 {
                        self.spawn_random_enemy(progress);
                    }
                }
            }
        }

        // Jefe: cada IA tiene su patrón propio
        if self.boss.is_some() {
            let ppos = self.player.pos;
            let player_radius = self.player.radius;
            let mut ring_bullets: Vec<Bullet> = Vec::new();
            let mut add_enemies: Vec<Enemy> = Vec::new();
            let mut contact = 0.0f32;
            if let Some(b) = self.boss.as_mut() {
                b.hit_flash = (b.hit_flash - dt * 3.5).max(0.0);
                let phase2 = b.hp <= b.max_hp * 0.5;
                let phase3 = b.kind == BossKind::Eternum && b.hp <= b.max_hp * 0.28;
                let spin = match b.kind {
                    BossKind::Nexus => if phase2 { 2.2 } else { 1.2 },
                    BossKind::Athena => 0.9,
                    BossKind::Genesis => if phase2 { 2.8 } else { 1.7 },
                    BossKind::Oblivion => 1.5,
                    BossKind::Eternum => if phase3 { 3.4 } else if phase2 { 2.6 } else { 1.5 },
                };
                b.rotation += dt * spin;
                b.spiral += dt;
                let speed = match b.kind {
                    BossKind::Nexus => if phase2 { 82.0 } else { 50.0 },
                    BossKind::Athena => 42.0,
                    BossKind::Genesis => 36.0,
                    BossKind::Oblivion => 56.0,
                    BossKind::Eternum => if phase2 { 76.0 } else { 48.0 },
                };
                let to_p = ppos - b.pos;
                let dist = to_p.length();
                let dir = if dist > 0.01 { to_p / dist } else { Vec2::ZERO };
                if dist > b.radius + player_radius - 6.0 {
                    b.pos += dir * speed * dt;
                }
                b.pos.x = b.pos.x.clamp(PLAY_X0 + b.radius, PLAY_X1 - b.radius);
                b.pos.y = b.pos.y.clamp(PLAY_Y0 + b.radius, PLAY_Y1 - b.radius);
                if dist < b.radius + player_radius - 4.0 {
                    contact = 20.0;
                }

                // Ataque principal de cada IA
                b.ring_timer -= dt;
                if b.ring_timer <= 0.0 {
                    match b.kind {
                        BossKind::Nexus => {
                            b.ring_timer = if phase2 { 2.3 } else { 3.3 };
                            let count = if phase2 { 18 } else { 14 };
                            let speed_b = if phase2 { 235.0 } else { 195.0 };
                            let offset = randf(0.0, TAU);
                            for i in 0..count {
                                let ang = offset + i as f32 * TAU / count as f32;
                                let d = vec2(ang.cos(), ang.sin());
                                ring_bullets.push(Bullet {
                                    pos: b.pos + d * (b.radius + 4.0),
                                    vel: d * speed_b,
                                    damage: 12.0,
                                    radius: 7.0,
                                    life: 4.5,
                                    pierce: 0,
                                    explode: 0.0,
                                    crit: false,
                                    hit_ids: Vec::new(),
                                    color: if phase2 { orange() } else { magenta() },
                                });
                            }
                        }
                        BossKind::Athena => {
                            // Abanico de lanzas apuntado al jugador
                            b.ring_timer = if phase2 { 1.9 } else { 2.7 };
                            let count = if phase2 { 7 } else { 5 };
                            let spread = 0.15;
                            let base = dir.y.atan2(dir.x);
                            for i in 0..count {
                                let ang =
                                    base + (i as f32 - (count as f32 - 1.0) / 2.0) * spread;
                                let d = vec2(ang.cos(), ang.sin());
                                ring_bullets.push(Bullet {
                                    pos: b.pos + d * (b.radius + 4.0),
                                    vel: d * 285.0,
                                    damage: 13.0,
                                    radius: 7.0,
                                    life: 4.2,
                                    pierce: 0,
                                    explode: 0.0,
                                    crit: false,
                                    hit_ids: Vec::new(),
                                    color: yellow(),
                                });
                            }
                        }
                        BossKind::Genesis => {
                            // Ráfagas rápidas giratorias
                            b.ring_timer = if phase2 { 0.85 } else { 1.25 };
                            let n = if phase2 { 12 } else { 8 };
                            let base = b.rotation;
                            let speed_b = if phase2 { 265.0 } else { 235.0 };
                            for i in 0..n {
                                let ang = base + i as f32 * TAU / n as f32;
                                let d = vec2(ang.cos(), ang.sin());
                                ring_bullets.push(Bullet {
                                    pos: b.pos + d * (b.radius + 4.0),
                                    vel: d * speed_b,
                                    damage: 10.0,
                                    radius: 6.0,
                                    life: 4.0,
                                    pierce: 0,
                                    explode: 0.0,
                                    crit: false,
                                    hit_ids: Vec::new(),
                                    color: green(),
                                });
                            }
                        }
                        BossKind::Oblivion => {
                            // Se desvanece y reaparece lejos antes de disparar
                            b.ring_timer = if phase2 { 2.4 } else { 3.2 };
                            if dist < 250.0 {
                                let np = vec2(
                                    randf(PLAY_X0 + 90.0, PLAY_X1 - 90.0),
                                    randf(PLAY_Y0 + 90.0, PLAY_Y1 - 90.0),
                                );
                                for _ in 0..14 {
                                    let a = randf(0.0, TAU);
                                    let life = randf(0.2, 0.45);
                                    self.particles.push(Particle {
                                        pos: b.pos + vec2(randf(-18.0, 18.0), randf(-18.0, 18.0)),
                                        vel: vec2(a.cos(), a.sin()) * randf(40.0, 160.0),
                                        life,
                                        max_life: life,
                                        radius: randf(2.0, 4.5),
                                        color: alpha(purple(), 0.85),
                                    });
                                }
                                b.pos = np;
                            }
                            let offset = randf(0.0, TAU);
                            for i in 0..12 {
                                let ang = offset + i as f32 * TAU / 12.0;
                                let d = vec2(ang.cos(), ang.sin());
                                ring_bullets.push(Bullet {
                                    pos: b.pos + d * (b.radius + 4.0),
                                    vel: d * 172.0,
                                    damage: 12.0,
                                    radius: 8.0,
                                    life: 5.0,
                                    pierce: 0,
                                    explode: 0.0,
                                    crit: false,
                                    hit_ids: Vec::new(),
                                    color: red(),
                                });
                            }
                        }
                        BossKind::Eternum => {
                            b.ring_timer =
                                if phase3 { 1.25 } else if phase2 { 1.85 } else { 2.5 };
                            let count = if phase3 { 24 } else if phase2 { 20 } else { 16 };
                            let speed_b =
                                if phase3 { 245.0 } else if phase2 { 220.0 } else { 190.0 };
                            let offset = randf(0.0, TAU);
                            for i in 0..count {
                                let ang = offset + i as f32 * TAU / count as f32;
                                let d = vec2(ang.cos(), ang.sin());
                                ring_bullets.push(Bullet {
                                    pos: b.pos + d * (b.radius + 4.0),
                                    vel: d * speed_b,
                                    damage: 13.0,
                                    radius: 7.0,
                                    life: 4.6,
                                    pierce: 0,
                                    explode: 0.0,
                                    crit: false,
                                    hit_ids: Vec::new(),
                                    color: if phase3 {
                                        rgb(1.0, 0.95, 0.7)
                                    } else if phase2 {
                                        orange()
                                    } else {
                                        yellow()
                                    },
                                });
                            }
                        }
                    }
                }

                // Patrones secundarios
                b.pattern_timer -= dt;
                if b.pattern_timer <= 0.0 {
                    match b.kind {
                        BossKind::Nexus => {
                            b.pattern_timer = 6.0;
                        }
                        BossKind::Athena => {
                            // Muro lento en cruz giratoria
                            b.pattern_timer = if phase2 { 3.2 } else { 4.4 };
                            let n = if phase2 { 10 } else { 8 };
                            let speed_b = if phase2 { 150.0 } else { 130.0 };
                            for i in 0..n {
                                let ang = b.rotation * 1.4 + i as f32 * TAU / n as f32;
                                let d = vec2(ang.cos(), ang.sin());
                                ring_bullets.push(Bullet {
                                    pos: b.pos + d * (b.radius + 4.0),
                                    vel: d * speed_b,
                                    damage: 11.0,
                                    radius: 8.0,
                                    life: 5.2,
                                    pierce: 0,
                                    explode: 0.0,
                                    crit: false,
                                    hit_ids: Vec::new(),
                                    color: cyan(),
                                });
                            }
                        }
                        BossKind::Genesis => {
                            // Chorros en espiral (dos llamas opuestas)
                            b.pattern_timer = 0.14;
                            let a1 = b.spiral * 4.2;
                            let a2 = a1 + PI;
                            for ang in [a1, a2] {
                                let d = vec2(ang.cos(), ang.sin());
                                ring_bullets.push(Bullet {
                                    pos: b.pos + d * (b.radius + 4.0),
                                    vel: d * 205.0
                                        + vec2(randf(-16.0, 16.0), randf(-16.0, 16.0)),
                                    damage: 9.0,
                                    radius: 5.5,
                                    life: 3.4,
                                    pierce: 0,
                                    explode: 0.0,
                                    crit: false,
                                    hit_ids: Vec::new(),
                                    color: orange(),
                                });
                            }
                        }
                        BossKind::Oblivion => {
                            // Espiral múltiple
                            b.pattern_timer = if phase2 { 0.12 } else { 0.17 };
                            let arms = if phase2 { 3 } else { 2 };
                            for k in 0..arms {
                                let ang = b.spiral * 3.2 + k as f32 * TAU / arms as f32;
                                let d = vec2(ang.cos(), ang.sin());
                                ring_bullets.push(Bullet {
                                    pos: b.pos + d * (b.radius + 4.0),
                                    vel: d * 185.0,
                                    damage: 11.0,
                                    radius: 6.0,
                                    life: 4.8,
                                    pierce: 0,
                                    explode: 0.0,
                                    crit: false,
                                    hit_ids: Vec::new(),
                                    color: magenta(),
                                });
                            }
                        }
                        BossKind::Eternum => {
                            // Espiral creciente (fases 2 y 3)
                            b.pattern_timer = if phase3 {
                                0.09
                            } else if phase2 {
                                0.13
                            } else {
                                0.19
                            };
                            let arms = if phase3 { 4 } else if phase2 { 3 } else { 2 };
                            let speed_b = if phase3 { 225.0 } else { 200.0 };
                            for k in 0..arms {
                                let ang = b.spiral * 2.6 + k as f32 * TAU / arms as f32;
                                let d = vec2(ang.cos(), ang.sin());
                                ring_bullets.push(Bullet {
                                    pos: b.pos + d * (b.radius + 4.0),
                                    vel: d * speed_b,
                                    damage: 12.0,
                                    radius: 6.5,
                                    life: 4.6,
                                    pierce: 0,
                                    explode: 0.0,
                                    crit: false,
                                    hit_ids: Vec::new(),
                                    color: cyan(),
                                });
                            }
                        }
                    }
                }

                // Invocaciones propias de cada IA
                b.summon_timer -= dt;
                if b.summon_timer <= 0.0 {
                    let (summon_kind, count, cd) = match b.kind {
                        BossKind::Nexus => (
                            EnemyKind::Drone,
                            if phase2 { 4 } else { 3 },
                            if phase2 { 5.2 } else { 7.5 },
                        ),
                        BossKind::Athena => (
                            EnemyKind::Shooter,
                            if phase2 { 3 } else { 2 },
                            if phase2 { 6.0 } else { 8.0 },
                        ),
                        BossKind::Genesis => (
                            EnemyKind::Kamikaze,
                            if phase2 { 3 } else { 2 },
                            if phase2 { 5.0 } else { 7.0 },
                        ),
                        BossKind::Oblivion => (
                            EnemyKind::Sniper,
                            if phase2 { 2 } else { 1 },
                            if phase2 { 7.0 } else { 9.0 },
                        ),
                        BossKind::Eternum => (
                            if phase2 {
                                EnemyKind::Kamikaze
                            } else {
                                EnemyKind::Drone
                            },
                            if phase3 { 4 } else if phase2 { 3 } else { 2 },
                            if phase3 { 4.2 } else if phase2 { 5.6 } else { 7.0 },
                        ),
                    };
                    b.summon_timer = cd;
                    let zhp = 1.0 + self.zone as f32 * 0.5;
                    for _ in 0..count {
                        let ang = randf(0.0, TAU);
                        let pos = b.pos + vec2(ang.cos(), ang.sin()) * (b.radius + 26.0);
                        let pos = vec2(
                            pos.x.clamp(PLAY_X0 + 20.0, PLAY_X1 - 20.0),
                            pos.y.clamp(PLAY_Y0 + 20.0, PLAY_Y1 - 20.0),
                        );
                        let (hp, radius, dmg, spd, xp, scrap, st) = match summon_kind {
                            EnemyKind::Drone => (18.0 * zhp, 11.0, 8.0, 120.0, 3, 2, 0.0),
                            EnemyKind::Shooter => (30.0 * zhp, 14.0, 9.0, 66.0, 5, 3, 1.6),
                            EnemyKind::Kamikaze => (16.0 * zhp, 11.0, 20.0, 150.0, 4, 2, 0.0),
                            _ => (36.0 * zhp, 14.0, 14.0, 58.0, 6, 5, 2.0),
                        };
                        add_enemies.push(Enemy {
                            id: self.next_id,
                            kind: summon_kind,
                            pos,
                            hp,
                            max_hp: hp,
                            radius,
                            speed: spd,
                            damage: dmg,
                            xp,
                            scrap,
                            shoot_timer: st,
                            hit_flash: 0.0,
                            wobble: randf(0.0, TAU),
                        });
                        self.next_id += 1;
                    }
                }
            }
            self.ebullets.extend(ring_bullets);
            self.enemies.extend(add_enemies);
            if contact > 0.0 {
                self.damage_player(contact);
                if self.screen != Screen::Playing {
                    return;
                }
            }
        }

        // Enemigos
        let ppos = self.player.pos;
        let mut new_ebullets: Vec<Bullet> = Vec::new();
        for e in self.enemies.iter_mut() {
            if e.hp <= 0.0 {
                continue;
            }
            e.hit_flash = (e.hit_flash - dt * 5.0).max(0.0);
            e.wobble += dt;
            let to_p = ppos - e.pos;
            let dist = to_p.length();
            let dir = if dist > 0.01 { to_p / dist } else { Vec2::ZERO };
            match e.kind {
                EnemyKind::Drone => {
                    let perp = vec2(-dir.y, dir.x);
                    let strafe = (e.wobble * 3.0 + e.id as f32).sin() * 0.35;
                    e.pos += (dir + perp * strafe) * e.speed * dt;
                }
                EnemyKind::Sentinel => {
                    e.pos += dir * e.speed * dt;
                }
                EnemyKind::Shooter => {
                    if dist > 300.0 {
                        e.pos += dir * e.speed * dt;
                    } else if dist < 210.0 {
                        e.pos -= dir * e.speed * 0.85 * dt;
                    } else {
                        let side = if e.id % 2 == 0 { 1.0 } else { -1.0 };
                        e.pos += vec2(-dir.y, dir.x) * side * e.speed * 0.55 * dt;
                    }
                    e.pos.x = e.pos.x.clamp(PLAY_X0 + e.radius, PLAY_X1 - e.radius);
                    e.pos.y = e.pos.y.clamp(PLAY_Y0 + e.radius, PLAY_Y1 - e.radius);
                    e.shoot_timer -= dt;
                    if e.shoot_timer <= 0.0 && dist < 560.0 {
                        e.shoot_timer = randf(1.9, 2.7);
                        new_ebullets.push(Bullet {
                            pos: e.pos + dir * (e.radius + 4.0),
                            vel: dir * 255.0,
                            damage: 9.0,
                            radius: 6.0,
                            life: 3.2,
                            pierce: 0,
                            explode: 0.0,
                            crit: false,
                            hit_ids: Vec::new(),
                            color: orange(),
                        });
                    }
                }
                EnemyKind::Kamikaze => {
                    e.pos += dir * e.speed * dt;
                    // Estalla al tocar al jugador (la explosión se resuelve al morir)
                    if dist < e.radius + self.player.radius + 4.0 {
                        e.hp = 0.0;
                    }
                }
                EnemyKind::Sniper => {
                    // Mantiene distancia larga y dispara ráfagas telegrafiadas
                    if dist > 520.0 {
                        e.pos += dir * e.speed * dt;
                    } else if dist < 320.0 {
                        e.pos -= dir * e.speed * 0.8 * dt;
                    } else {
                        let side = if e.id % 2 == 0 { 1.0 } else { -1.0 };
                        e.pos += vec2(-dir.y, dir.x) * side * e.speed * 0.45 * dt;
                    }
                    e.pos.x = e.pos.x.clamp(PLAY_X0 + e.radius, PLAY_X1 - e.radius);
                    e.pos.y = e.pos.y.clamp(PLAY_Y0 + e.radius, PLAY_Y1 - e.radius);
                    e.shoot_timer -= dt;
                    if e.shoot_timer <= 0.0 && dist < 780.0 {
                        e.shoot_timer = randf(2.6, 3.4);
                        for k in 0..3 {
                            new_ebullets.push(Bullet {
                                pos: e.pos + dir * (e.radius + 4.0 + k as f32 * 24.0),
                                vel: dir * 430.0,
                                damage: 13.0,
                                radius: 5.5,
                                life: 3.0,
                                pierce: 0,
                                explode: 0.0,
                                crit: false,
                                hit_ids: Vec::new(),
                                color: cyan(),
                            });
                        }
                    }
                }
                EnemyKind::Splitter => {
                    e.pos += dir * e.speed * dt;
                }
            }
        }
        self.ebullets.extend(new_ebullets);

        let mut contact = 0.0f32;
        for e in self.enemies.iter() {
            if e.hp > 0.0 && e.pos.distance(ppos) < e.radius + self.player.radius - 2.0 {
                contact = contact.max(e.damage);
            }
        }
        if contact > 0.0 {
            self.damage_player(contact);
            if self.screen != Screen::Playing {
                return;
            }
        }

        // Balas del jugador
        let mut death_fx: Vec<(Vec2, Color)> = Vec::new();
        let mut blasts: Vec<(Vec2, f32, f32)> = Vec::new();
        let n_bullets = self.bullets.len();
        for bi in 0..n_bullets {
            if self.bullets[bi].life <= 0.0 {
                continue;
            }
            let bvel = self.bullets[bi].vel;
            self.bullets[bi].pos += bvel * dt;
            self.bullets[bi].life -= dt;
            let bpos = self.bullets[bi].pos;
            if bpos.x < PLAY_X0 - 24.0
                || bpos.x > PLAY_X1 + 24.0
                || bpos.y < PLAY_Y0 - 24.0
                || bpos.y > PLAY_Y1 + 24.0
            {
                self.bullets[bi].life = 0.0;
                continue;
            }
            // Enemigos
            let mut hit_any = false;
            for e in self.enemies.iter_mut() {
                if e.hp <= 0.0 || self.bullets[bi].life <= 0.0 {
                    continue;
                }
                let rr = e.radius + self.bullets[bi].radius;
                if e.pos.distance_squared(bpos) <= rr * rr
                    && !self.bullets[bi].hit_ids.contains(&e.id)
                {
                    let dmg = self.bullets[bi].damage;
                    let crit = self.bullets[bi].crit;
                    let col = self.bullets[bi].color;
                    let expl = self.bullets[bi].explode;
                    e.hp -= dmg;
                    e.hit_flash = 1.0;
                    self.bullets[bi].hit_ids.push(e.id);
                    if expl > 0.0 {
                        blasts.push((bpos, expl, dmg));
                        self.bullets[bi].explode = 0.0;
                    }
                    hit_any = true;
                    death_fx.push((bpos, col));
                    self.floaters.push(Floater {
                        pos: e.pos + vec2(randf(-8.0, 8.0), -e.radius - 6.0),
                        text: if crit {
                            format!("{:.0}!", dmg)
                        } else {
                            format!("{:.0}", dmg)
                        },
                        life: if crit { 0.65 } else { 0.45 },
                        max_life: if crit { 0.65 } else { 0.45 },
                        color: if crit { yellow() } else { Color::new(1.0, 1.0, 1.0, 0.95) },
                        size: if crit { 21.0 } else { 15.0 },
                    });
                    if self.bullets[bi].pierce == 0 {
                        self.bullets[bi].life = 0.0;
                    } else {
                        self.bullets[bi].pierce -= 1;
                    }
                    if self.bullets[bi].life <= 0.0 {
                        break;
                    }
                }
            }
            // Jefe
            if !hit_any && self.bullets[bi].life > 0.0 {
                let mut boss_dmg = 0.0f32;
                let mut boss_crit = false;
                let mut boss_col = Color::new(1.0, 1.0, 1.0, 1.0);
                let mut boss_pos = Vec2::ZERO;
                let mut consumed = false;
                let mut hit_boss = false;
                if let Some(b) = self.boss.as_mut() {
                    let rr = b.radius + self.bullets[bi].radius;
                    if b.hp > 0.0
                        && b.pos.distance_squared(bpos) <= rr * rr
                        && !self.bullets[bi].hit_ids.contains(&0)
                    {
                        boss_dmg = self.bullets[bi].damage;
                        boss_crit = self.bullets[bi].crit;
                        boss_col = self.bullets[bi].color;
                        boss_pos = b.pos;
                        b.hp -= boss_dmg;
                        b.hit_flash = 1.0;
                        self.bullets[bi].hit_ids.push(0);
                        if self.bullets[bi].pierce == 0 {
                            consumed = true;
                        } else {
                            self.bullets[bi].pierce -= 1;
                        }
                        hit_boss = true;
                    }
                }
                if hit_boss {
                    let expl = self.bullets[bi].explode;
                    if expl > 0.0 {
                        blasts.push((bpos, expl, boss_dmg));
                        self.bullets[bi].explode = 0.0;
                    }
                    if consumed {
                        self.bullets[bi].life = 0.0;
                    }
                    death_fx.push((bpos, boss_col));
                    self.floaters.push(Floater {
                        pos: boss_pos + vec2(randf(-20.0, 20.0), -20.0),
                        text: if boss_crit {
                            format!("{:.0}!", boss_dmg)
                        } else {
                            format!("{:.0}", boss_dmg)
                        },
                        life: 0.55,
                        max_life: 0.55,
                        color: if boss_crit { yellow() } else { Color::new(1.0, 1.0, 1.0, 0.95) },
                        size: if boss_crit { 24.0 } else { 17.0 },
                    });
                }
            }
        }
        // Explosiones de plasma (Cañón de plasma)
        for (bpos, radius, dmg) in blasts {
            self.novas.push(NovaFx {
                pos: bpos,
                age: 0.0,
                max_age: 0.30,
                max_radius: radius,
                color: purple(),
            });
            self.shake = self.shake.max(0.17);
            let splash = dmg * 0.7;
            for e in self.enemies.iter_mut() {
                if e.hp > 0.0 && e.pos.distance(bpos) < radius + e.radius {
                    e.hp -= splash;
                    e.hit_flash = 1.0;
                }
            }
            if let Some(b) = self.boss.as_mut() {
                if b.hp > 0.0 && b.pos.distance(bpos) < radius + b.radius {
                    b.hp -= splash;
                    b.hit_flash = 1.0;
                }
            }
            for _ in 0..22 {
                let ang = randf(0.0, TAU);
                let sp = randf(60.0, 320.0);
                let life = randf(0.18, 0.42);
                let col = if randf(0.0, 1.0) < 0.5 { purple() } else { orange() };
                self.particles.push(Particle {
                    pos: bpos + vec2(ang.cos(), ang.sin()) * randf(2.0, radius * 0.45),
                    vel: vec2(ang.cos(), ang.sin()) * sp,
                    life,
                    max_life: life,
                    radius: randf(2.0, 4.2),
                    color: alpha(col, 0.9),
                });
            }
        }
        for (pos, col) in death_fx {
            for _ in 0..4 {
                let ang = randf(0.0, TAU);
                let sp = randf(35.0, 150.0);
                let life = randf(0.14, 0.32);
                self.particles.push(Particle {
                    pos,
                    vel: vec2(ang.cos(), ang.sin()) * sp,
                    life,
                    max_life: life,
                    radius: randf(1.5, 3.2),
                    color: alpha(col, 0.95),
                });
            }
        }
        self.bullets.retain(|b| b.life > 0.0);

        // Balas enemigas
        let ppos = self.player.pos;
        let pr = self.player.radius;
        let mut player_hit = 0.0f32;
        for eb in self.ebullets.iter_mut() {
            if eb.life <= 0.0 {
                continue;
            }
            eb.pos += eb.vel * dt;
            eb.life -= dt;
            if eb.pos.x < PLAY_X0 - 10.0
                || eb.pos.x > PLAY_X1 + 10.0
                || eb.pos.y < PLAY_Y0 - 10.0
                || eb.pos.y > PLAY_Y1 + 10.0
            {
                eb.life = 0.0;
                continue;
            }
            let rr = pr + eb.radius;
            if eb.pos.distance_squared(ppos) <= rr * rr {
                player_hit = player_hit.max(eb.damage);
                eb.life = 0.0;
            }
        }
        self.ebullets.retain(|b| b.life > 0.0);
        if player_hit > 0.0 {
            self.damage_player(player_hit);
            if self.screen != Screen::Playing {
                return;
            }
        }

        // Muerte de enemigos y botín
        let mut i = 0usize;
        while i < self.enemies.len() {
            if self.enemies[i].hp <= 0.0 {
                let e = self.enemies.remove(i);
                self.kills += 1;
                let col = match e.kind {
                    EnemyKind::Drone => orange(),
                    EnemyKind::Sentinel => red(),
                    EnemyKind::Shooter => purple(),
                    EnemyKind::Kamikaze => yellow(),
                    EnemyKind::Sniper => cyan(),
                    EnemyKind::Splitter => green(),
                };
                let burst = if e.kind == EnemyKind::Kamikaze { 22 } else { 10 };
                for _ in 0..burst {
                    let ang = randf(0.0, TAU);
                    let sp = randf(
                        40.0,
                        if e.kind == EnemyKind::Kamikaze {
                            320.0
                        } else {
                            210.0
                        },
                    );
                    let life = randf(0.2, 0.5);
                    self.particles.push(Particle {
                        pos: e.pos,
                        vel: vec2(ang.cos(), ang.sin()) * sp,
                        life,
                        max_life: life,
                        radius: randf(2.0, 4.5),
                        color: alpha(col, 0.9),
                    });
                }
                // Kamikaze: estalla en área
                if e.kind == EnemyKind::Kamikaze {
                    self.novas.push(NovaFx {
                        pos: e.pos,
                        age: 0.0,
                        max_age: 0.28,
                        max_radius: 86.0,
                        color: orange(),
                    });
                    self.shake = self.shake.max(0.15);
                    let d = e.pos.distance(self.player.pos);
                    if d < 86.0 + self.player.radius {
                        self.damage_player(24.0 + self.zone as f32 * 2.0);
                        if self.screen != Screen::Playing {
                            return;
                        }
                    }
                }
                // Divisor: al morir se parte en dos drones
                if e.kind == EnemyKind::Splitter {
                    let prog = if self.wave_time_total > 0.01 {
                        (1.0 - self.wave_time_left / self.wave_time_total).clamp(0.0, 1.0)
                    } else {
                        0.85
                    };
                    for side in [-1.0f32, 1.0] {
                        let p = vec2(
                            (e.pos.x + randf(-10.0, 10.0)).clamp(PLAY_X0 + 14.0, PLAY_X1 - 14.0),
                            (e.pos.y + side * 20.0).clamp(PLAY_Y0 + 14.0, PLAY_Y1 - 14.0),
                        );
                        let child = self.make_enemy(EnemyKind::Drone, p, prog);
                        self.enemies.push(child);
                    }
                }
                let missing = 1.0 - (self.player.hp / self.player.max_hp.max(1.0)).clamp(0.0, 1.0);
                let drop = if randf(0.0, 1.0) < 0.055 + missing * 0.09 {
                    PickupKind::Med(18.0)
                } else {
                    PickupKind::Xp {
                        xp: e.xp as f32,
                        scrap: e.scrap as f32,
                    }
                };
                self.pickups.push(Pickup {
                    pos: e.pos + vec2(randf(-6.0, 6.0), randf(-6.0, 6.0)),
                    kind: drop,
                    age: 0.0,
                });
            } else {
                i += 1;
            }
        }

        // Muerte del jefe
        let boss_dead = self
            .boss
            .as_ref()
            .map(|b| b.hp <= 0.0)
            .unwrap_or(false);
        if boss_dead {
            let bpos = self
                .boss
                .as_ref()
                .map(|b| b.pos)
                .unwrap_or(vec2(W / 2.0, H / 2.0));
            self.boss = None;
            self.kills += 1;
            self.shake = 1.0;
            self.ebullets.clear();
            for _ in 0..90 {
                let ang = randf(0.0, TAU);
                let sp = randf(40.0, 420.0);
                let life = randf(0.4, 1.1);
                let col = if randf(0.0, 1.0) < 0.5 { magenta() } else { cyan() };
                self.particles.push(Particle {
                    pos: bpos + vec2(randf(-18.0, 18.0), randf(-18.0, 18.0)),
                    vel: vec2(ang.cos(), ang.sin()) * sp,
                    life,
                    max_life: life,
                    radius: randf(2.0, 6.5),
                    color: alpha(col, 0.95),
                });
            }
            self.on_mission_complete();
            return;
        }

        // Recogida de chatarra y botiquines
        let pickup_r = self.player.pickup_radius;
        for pk in self.pickups.iter_mut() {
            pk.age += dt;
            let to = ppos - pk.pos;
            let dist = to.length();
            if dist < pickup_r && dist > 0.5 {
                let pull = 180.0 + (1.0 - dist / pickup_r) * 560.0;
                pk.pos += (to / dist) * pull * dt;
            }
        }
        let mut collected: Vec<PickupKind> = Vec::new();
        let mut j = 0usize;
        while j < self.pickups.len() {
            let to = self.pickups[j].pos - ppos;
            if to.length() < self.player.radius + 16.0 {
                collected.push(self.pickups.remove(j).kind);
            } else {
                j += 1;
            }
        }
        for pk in collected {
            match pk {
                PickupKind::Xp { xp, scrap } => {
                    self.scrap += scrap;
                    let old_level = self.player.level;
                    self.add_xp(xp);
                    if self.player.level > old_level {
                        // Aviso flotante sin interrumpir la acción
                        self.floaters.push(Floater {
                            pos: self.player.pos + vec2(0.0, -40.0),
                            text: format!("NIVEL {}", self.player.level),
                            life: 1.0,
                            max_life: 1.0,
                            color: yellow(),
                            size: 18.0,
                        });
                    }
                }
                PickupKind::Med(v) => {
                    self.player.hp = (self.player.hp + v).min(self.player.max_hp);
                }
            }
        }
        // Las mejoras de nivel se eligen al terminar la oleada: no se interrumpe el combate.

        // Partículas, textos flotantes y ondas Nova
        for p in self.particles.iter_mut() {
            p.pos += p.vel * dt;
            p.vel *= (1.0 - dt * 2.4).max(0.0);
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);
        for f in self.floaters.iter_mut() {
            f.pos.y -= 34.0 * dt;
            f.life -= dt;
        }
        self.floaters.retain(|f| f.life > 0.0);
        for n in self.novas.iter_mut() {
            n.age += dt;
        }
        self.novas.retain(|n| n.age < n.max_age);
    }

    // -----------------------------------------------------------------------
    // Dibujo: helpers de formas
    // -----------------------------------------------------------------------

    fn draw(&self) {
        let t = get_time() as f32;
        clear_background(Color::new(0.0, 0.0, 0.0, 1.0));
        // Escala la vista virtual 1280×720 a cualquier tamaño de ventana o pantalla
        let (scale, _, _) = view_map();
        let cam = Camera2D {
            target: vec2(W / 2.0, H / 2.0),
            zoom: vec2(2.0 / (W * scale), 2.0 / (H * scale)),
            ..Default::default()
        };
        set_camera(&cam);
        match self.screen {
            Screen::Title => self.draw_title(t),
            Screen::Missions => self.draw_missions(t),
            Screen::Intro(i) => self.draw_intro(i, t),
            Screen::Briefing(z) => self.draw_briefing(z, t),
            Screen::Playing => self.draw_world(t),
            Screen::Paused => {
                self.draw_world(t);
                self.draw_paused(t);
            }
            Screen::LevelUp => {
                self.draw_world(t);
                self.draw_levelup(t);
            }
            Screen::Shop => {
                self.draw_world(t);
                self.draw_shop(t);
            }
            Screen::ZoneClear => {
                self.draw_world(t);
                self.draw_zoneclear(t);
            }
            Screen::GameOver => {
                self.draw_world(t);
                self.draw_gameover(t);
            }
            Screen::Victory => {
                self.draw_world(t);
                self.draw_victory(t);
            }
        }
        // Ayudas táctiles por encima de todo (joystick y mira)
        self.draw_touch_controls();
        set_default_camera();
    }

    fn draw_touch_controls(&self) {
        if let Some(_) = self.touch_move_id {
            let o = self.touch_move_origin;
            draw_circle(o.x, o.y, 62.0, Color::new(0.03, 0.05, 0.07, 0.32));
            draw_circle_lines(o.x, o.y, 62.0, 2.4, alpha(cyan(), 0.5));
            let k = o + self.touch_move_vec * 62.0;
            draw_circle(k.x, k.y, 27.0, alpha(cyan(), 0.34));
            draw_circle_lines(k.x, k.y, 27.0, 2.2, alpha(cyan(), 0.9));
            draw_circle(k.x, k.y, 6.0, alpha(cyan(), 0.9));
        }
        if self.screen == Screen::Playing {
            if let Some(p) = self.touch_aim {
                let z = self.player.pos;
                draw_line(z.x, z.y, p.x, p.y, 1.3, alpha(yellow(), 0.2));
                draw_circle_lines(p.x, p.y, 24.0, 2.2, alpha(yellow(), 0.75));
                draw_circle(p.x, p.y, 4.0, alpha(yellow(), 0.85));
            }
            if self.touch_mode {
                // Botón táctil de pausa (esquina inferior derecha)
                let (x, y, w, h) = pause_touch_rect();
                let cx = x + w / 2.0;
                let cy = y + h / 2.0;
                draw_circle(cx, cy, 27.0, Color::new(0.03, 0.05, 0.07, 0.55));
                draw_circle_lines(cx, cy, 27.0, 2.2, alpha(cyan(), 0.65));
                draw_rectangle(cx - 8.0, cy - 10.0, 5.0, 20.0, alpha(cyan(), 0.92));
                draw_rectangle(cx + 3.0, cy - 10.0, 5.0, 20.0, alpha(cyan(), 0.92));
            }
        }
    }
}

fn orect(center: Vec2, w: f32, h: f32, rot: f32, color: Color) {
    draw_rectangle_ex(
        center.x,
        center.y,
        w,
        h,
        DrawRectangleParams {
            offset: vec2(0.5, 0.5),
            rotation: rot,
            color,
        },
    );
}

fn rp(origin: Vec2, ang: f32, x: f32, y: f32) -> Vec2 {
    let (s, c) = ang.sin_cos();
    origin + vec2(x * c - y * s, x * s + y * c)
}

fn limb(a: Vec2, b: Vec2, thick: f32, color: Color) {
    draw_line(a.x, a.y, b.x, b.y, thick, color);
    draw_circle(a.x, a.y, thick * 0.5, color);
    draw_circle(b.x, b.y, thick * 0.5, color);
}

fn hash01(n: f32) -> f32 {
    ((n * 12.9898).sin() * 43758.547).fract().abs()
}

fn panel(x: f32, y: f32, w: f32, h: f32, fill: Color, border: Color) {
    draw_rectangle(x + 4.0, y + 5.0, w, h, Color::new(0.0, 0.0, 0.0, 0.35));
    draw_rectangle(x, y, w, h, fill);
    draw_rectangle_lines(x, y, w, h, 2.0, border);
}

fn dim_screen(a: f32) {
    draw_rectangle(0.0, 0.0, W, H, Color::new(0.01, 0.015, 0.025, a));
}

// ---------------------------------------------------------------------------
// Vista escalable (ventana redimensionable / navegador) y puntero táctil
// ---------------------------------------------------------------------------

/// Devuelve (escala, offset_x, offset_y) que encaja el lienzo virtual 1280×720
/// centrado dentro de la ventana real (con bandas negras si hace falta).
fn view_map() -> (f32, f32, f32) {
    let sw = screen_width().max(1.0);
    let sh = screen_height().max(1.0);
    let scale = (sw / W).min(sh / H).max(0.01);
    let ox = (sw - W * scale) * 0.5;
    let oy = (sh - H * scale) * 0.5;
    (scale, ox, oy)
}

fn to_virtual(x: f32, y: f32) -> Vec2 {
    let (s, ox, oy) = view_map();
    vec2((x - ox) / s, (y - oy) / s)
}

fn mouse_virtual() -> Vec2 {
    let (mx, my) = mouse_position();
    to_virtual(mx, my)
}

/// Clic de ratón o toque nuevo en pantalla.
fn tap_pressed() -> bool {
    is_mouse_button_pressed(MouseButton::Left)
        || touches().iter().any(|t| t.phase == TouchPhase::Started)
}

/// ¿Un toque nuevo empezó dentro del rectángulo virtual indicado?
fn touch_started_at_rect(r: (f32, f32, f32, f32)) -> bool {
    touches().iter().any(|t| {
        if t.phase != TouchPhase::Started {
            return false;
        }
        let p = to_virtual(t.position.x, t.position.y);
        in_rect(p.x, p.y, r.0, r.1, r.2, r.3)
    })
}

fn hp_color(ratio: f32) -> Color {
    if ratio > 0.55 {
        green()
    } else if ratio > 0.28 {
        yellow()
    } else {
        red()
    }
}

fn draw_bar(x: f32, y: f32, w: f32, h: f32, ratio: f32, fill: Color, back: Color) {
    draw_rectangle(x, y, w, h, back);
    let fw = (w * ratio.clamp(0.0, 1.0)).max(0.0);
    if fw > 0.0 {
        draw_rectangle(x, y, fw, h, fill);
        draw_rectangle(x, y, fw, (h * 0.35).max(1.0), Color::new(1.0, 1.0, 1.0, 0.16));
    }
    draw_rectangle_lines(x, y, w, h, 1.5, Color::new(0.0, 0.0, 0.0, 0.55));
}

// ---------------------------------------------------------------------------
// Fondo de ciudad en ruinas y arena (campo real)
// ---------------------------------------------------------------------------

fn draw_city_backdrop(zone: usize, t: f32) {
    if zone == 0 {
        draw_city_backdrop_nexus(t);
        return;
    }
    // Cielo y silueta propios de cada IA: (arriba, abajo, orbe, capa1, capa2, acento)
    let (top, bottom, orb, l1, l2, accent) = match zone {
        1 => (
            (0.05, 0.09, 0.2),
            (0.2, 0.28, 0.46),
            (1.0, 0.85, 0.45),
            (0.11, 0.14, 0.25),
            (0.07, 0.09, 0.17),
            yellow(),
        ),
        2 => (
            (0.05, 0.09, 0.07),
            (0.16, 0.2, 0.14),
            (0.95, 0.55, 0.2),
            (0.1, 0.14, 0.11),
            (0.06, 0.09, 0.07),
            green(),
        ),
        3 => (
            (0.09, 0.03, 0.04),
            (0.26, 0.09, 0.08),
            (1.0, 0.35, 0.22),
            (0.16, 0.07, 0.07),
            (0.1, 0.04, 0.05),
            red(),
        ),
        _ => (
            (0.1, 0.07, 0.02),
            (0.32, 0.24, 0.12),
            (1.0, 0.92, 0.65),
            (0.2, 0.15, 0.07),
            (0.12, 0.09, 0.05),
            yellow(),
        ),
    };
    let bands = 30;
    for i in 0..bands {
        let k = i as f32 / bands as f32;
        let c = Color::new(
            top.0 + (bottom.0 - top.0) * k,
            top.1 + (bottom.1 - top.1) * k,
            top.2 + (bottom.2 - top.2) * k,
            1.0,
        );
        draw_rectangle(0.0, H * k - 1.0, W, H / bands as f32 + 2.0, c);
    }
    // Orbe / sol / luna de la zona
    for i in (1..=7).rev() {
        let r = 90.0 + i as f32 * 55.0;
        draw_circle(W * 0.72, H * 0.34, r, Color::new(orb.0, orb.1, orb.2, 0.02));
    }
    draw_circle(W * 0.72, H * 0.32, 46.0, Color::new(orb.0, orb.1, orb.2, 0.78));
    // Skyline en dos capas
    for (li, (base, col)) in [(0.62f32, l1), (0.72f32, l2)].iter().enumerate() {
        let count = 26;
        for i in 0..count {
            let fi = i as f32;
            let w = 34.0 + hash01(fi * 3.1 + li as f32 * 17.0) * 58.0;
            let h = 70.0 + hash01(fi * 7.7 + li as f32 * 31.0) * 250.0;
            let x = -20.0 + fi * (W + 40.0) / count as f32;
            let y = H * base - h;
            draw_rectangle(x, y, w, h + 30.0, rgb(col.0, col.1, col.2));
            match zone {
                1 => {
                    // Columnas y frontones de la ciudadela de ATHENA
                    draw_rectangle(
                        x + 6.0,
                        y - 8.0,
                        w - 12.0,
                        8.0,
                        rgb(col.0 * 1.5, col.1 * 1.5, col.2 * 1.5),
                    );
                    for c in 0..3 {
                        let lit = hash01(fi * 5.7 + c as f32 * 3.1 + li as f32 * 2.0) > 0.5;
                        if lit {
                            draw_rectangle(
                                x + 8.0 + c as f32 * (w - 16.0) / 3.0,
                                y + 14.0,
                                3.0,
                                h - 28.0,
                                alpha(accent, 0.25),
                            );
                        }
                    }
                }
                2 => {
                    // Chimeneas industriales y luces de fábrica de GENESIS
                    if i % 3 == 0 {
                        draw_rectangle(
                            x + w * 0.35,
                            y - 46.0,
                            w * 0.22,
                            46.0,
                            rgb(col.0 * 1.2, col.1 * 1.2, col.2 * 1.2),
                        );
                        draw_circle(
                            x + w * 0.46,
                            y - 50.0,
                            10.0 + (t * 1.5 + fi).sin() * 3.0,
                            Color::new(0.6, 0.65, 0.55, 0.10),
                        );
                    }
                    for wy in 0..2 {
                        let lit = hash01(fi * 9.1 + wy as f32 * 3.3 + li as f32 * 4.0) > 0.55;
                        if lit {
                            draw_rectangle(
                                x + 8.0,
                                y + 16.0 + wy as f32 * 22.0,
                                w - 16.0,
                                5.0,
                                alpha(accent, 0.26),
                            );
                        }
                    }
                }
                3 => {
                    // Ruinas rotas y resplandor de incendios de OBLIVION
                    if hash01(fi * 4.3 + li as f32 * 9.0) > 0.4 {
                        draw_triangle(
                            vec2(x, y),
                            vec2(x + w * 0.6, y - 18.0),
                            vec2(x + w, y),
                            rgb(col.0, col.1, col.2),
                        );
                    }
                    if hash01(fi * 6.7) > 0.7 {
                        draw_circle(x + w * 0.5, y + h * 0.5, 18.0, Color::new(1.0, 0.35, 0.15, 0.08));
                    }
                }
                _ => {
                    // Torres doradas del núcleo de ETERNUM
                    if hash01(fi * 5.3 + li as f32 * 11.0) > 0.35 {
                        draw_rectangle(x + w * 0.4, y - 20.0, 4.0, 20.0, alpha(accent, 0.35));
                        draw_circle(
                            x + w * 0.4 + 2.0,
                            y - 22.0,
                            4.0,
                            alpha(accent, 0.6 + 0.3 * (t * 2.0 + fi).sin()),
                        );
                    }
                }
            }
        }
    }
    let g = match zone {
        1 => (0.07, 0.09, 0.14),
        2 => (0.05, 0.07, 0.055),
        3 => (0.08, 0.04, 0.04),
        _ => (0.1, 0.08, 0.045),
    };
    draw_rectangle(0.0, H * 0.72, W, H * 0.3, rgb(g.0, g.1, g.2));
}

fn draw_city_backdrop_nexus(t: f32) {
    // Cielo nocturno con franjas de gradiente
    let bands = 30;
    for i in 0..bands {
        let k = i as f32 / bands as f32;
        let c = Color::new(
            0.025 + 0.055 * k,
            0.035 + 0.075 * k,
            0.065 + 0.11 * k,
            1.0,
        );
        draw_rectangle(0.0, H * k - 1.0, W, H / bands as f32 + 2.0, c);
    }
    // Resplandor lejano de la ciudad
    for i in (1..=7).rev() {
        let r = 90.0 + i as f32 * 55.0;
        draw_circle(
            W * 0.72,
            H * 0.34,
            r,
            Color::new(1.0, 0.28, 0.22, 0.018),
        );
    }
    draw_circle(W * 0.72, H * 0.32, 46.0, Color::new(1.0, 0.35, 0.25, 0.75));
    draw_circle(W * 0.70, H * 0.30, 34.0, Color::new(0.08, 0.06, 0.09, 0.82));

    // Skyline de ruinas en dos capas
    let layers = [(0.62, 0.1, 0.13, 0.16), (0.72, 0.06, 0.09, 0.12)];
    for (li, (base, col_r, col_g, col_b)) in layers.iter().enumerate() {
        let count = 26;
        for i in 0..count {
            let fi = i as f32;
            let w = 34.0 + hash01(fi * 3.1 + li as f32 * 17.0) * 58.0;
            let h = 70.0 + hash01(fi * 7.7 + li as f32 * 31.0) * 250.0;
            let x = -20.0 + fi * (W + 40.0) / count as f32;
            let y = H * base - h;
            draw_rectangle(x, y, w, h + 30.0, Color::new(*col_r, *col_g, *col_b, 1.0));
            // Ventanas encendidas ocasionales
            if hash01(fi * 5.3 + li as f32 * 11.0) > 0.45 {
                for wy in 0..3 {
                    for wx in 0..2 {
                        let lit = hash01(fi * 9.1 + wy as f32 * 3.3 + wx as f32 * 1.7 + li as f32 * 4.0);
                        if lit > 0.72 {
                            let flick = 0.55 + 0.35 * (t * 2.0 + fi + wy as f32).sin();
                            draw_rectangle(
                                x + 7.0 + wx as f32 * 17.0,
                                y + 12.0 + wy as f32 * 22.0,
                                7.0,
                                10.0,
                                Color::new(1.0, 0.72, 0.38, 0.38 * flick),
                            );
                        }
                    }
                }
            }
        }
    }
    // Línea de suelo lejana
    draw_rectangle(0.0, H * 0.72, W, H * 0.3, rgb(0.035, 0.045, 0.065));
    // Escombros y ruinas en primer plano inferior
    for i in 0..18 {
        let fi = i as f32;
        let x = fi * 74.0 + hash01(fi * 2.7) * 30.0 - 20.0;
        let w = 40.0 + hash01(fi * 4.1) * 55.0;
        let h = 20.0 + hash01(fi * 6.3) * 65.0;
        let y = H - h - 18.0;
        draw_rectangle(x, y, w, h + 20.0, rgb(0.05, 0.062, 0.085));
        draw_triangle(
            vec2(x, y),
            vec2(x + w * 0.55, y - 14.0 * hash01(fi * 8.9)),
            vec2(x + w, y),
            rgb(0.055, 0.068, 0.092),
        );
    }
}

/// Fondo de la arena según la IA de la zona (NEXUS conserva el asfalto original).
fn draw_arena_bg(zone: usize, off: Vec2) {
    if zone == 0 {
        draw_arena_bg_nexus(off);
        return;
    }
    let ox = off.x;
    let oy = off.y;
    let w = PLAY_X1 - PLAY_X0;
    let h = PLAY_Y1 - PLAY_Y0;
    let x0 = PLAY_X0 + ox;
    let y0 = PLAY_Y0 + oy;

    // Paleta por zona: (base, banda, acera, bordillo, acento)
    let (base, band, walk, curb, accent) = match zone {
        1 => (
            rgb(0.24, 0.27, 0.34),
            Color::new(0.0, 0.0, 0.0, 0.10),
            rgb(0.42, 0.45, 0.52),
            rgb(0.62, 0.65, 0.7),
            yellow(),
        ),
        2 => (
            rgb(0.15, 0.18, 0.16),
            Color::new(0.0, 0.0, 0.0, 0.16),
            rgb(0.24, 0.28, 0.24),
            rgb(0.45, 0.48, 0.4),
            green(),
        ),
        3 => (
            rgb(0.17, 0.115, 0.12),
            Color::new(0.05, 0.0, 0.0, 0.2),
            rgb(0.23, 0.155, 0.15),
            rgb(0.42, 0.29, 0.26),
            red(),
        ),
        _ => (
            rgb(0.21, 0.185, 0.13),
            Color::new(0.05, 0.03, 0.0, 0.16),
            rgb(0.36, 0.31, 0.21),
            rgb(0.78, 0.64, 0.33),
            yellow(),
        ),
    };
    // Marco exterior
    draw_rectangle(x0 - 10.0, y0 - 10.0, w + 20.0, h + 20.0, rgb(0.035, 0.04, 0.05));
    draw_rectangle(x0 - 10.0, y0 - 10.0, w + 20.0, h + 20.0, rgb(0.055, 0.062, 0.075));
    // Suelo base y variación
    draw_rectangle(x0, y0, w, h, base);
    for i in 0..16 {
        let by = y0 + h * (i as f32 + 0.5) / 16.0;
        if i % 2 == 0 {
            draw_rectangle(x0, by - h / 32.0, w, h / 16.0, band);
        }
    }
    for i in 0..10 {
        let fi = i as f32;
        let bx = x0 + w * fi / 10.0;
        let a = 0.025 + 0.035 * hash01(fi * 5.1 + zone as f32);
        draw_rectangle(bx, y0, w / 10.0, h, Color::new(1.0, 1.0, 1.0, a));
    }

    // Motivo característico de cada zona
    match zone {
        1 => {
            // Ciudadela de ATHENA: losas de mármol, columnas y filigrana dorada
            for gx in 0..12 {
                let lx = x0 + gx as f32 * (w / 12.0);
                draw_line(lx, y0, lx, y0 + h, 1.2, Color::new(0.7, 0.8, 1.0, 0.10));
            }
            for gy in 0..7 {
                let ly = y0 + gy as f32 * (h / 7.0);
                draw_line(x0, ly, x0 + w, ly, 1.2, Color::new(0.7, 0.8, 1.0, 0.10));
            }
            for k in 0..5 {
                let cx = x0 + w / 2.0 - 240.0 + k as f32 * 120.0;
                draw_poly(cx, y0 + h / 2.0, 4, 22.0, PI / 4.0, alpha(accent, 0.10));
                draw_poly(cx, y0 + h / 2.0, 4, 16.0, PI / 4.0, alpha(accent, 0.18));
            }
            for cx in [x0 + 36.0, x0 + w - 36.0] {
                for cy in [y0 + 58.0, y0 + h - 58.0] {
                    draw_circle(cx, cy, 22.0, Color::new(0.6, 0.62, 0.7, 0.16));
                    draw_circle_lines(cx, cy, 22.0, 2.0, alpha(accent, 0.2));
                }
            }
        }
        2 => {
            // Fábrica de GENESIS: placas metálicas, franjas de peligro y rejillas
            for gx in 0..8 {
                let lx = x0 + 40.0 + gx as f32 * (w - 80.0) / 7.0;
                for gy in 0..4 {
                    let ly = y0 + 70.0 + gy as f32 * 108.0;
                    draw_rectangle_lines(
                        lx - 48.0,
                        ly - 36.0,
                        96.0,
                        72.0,
                        1.6,
                        Color::new(0.55, 0.62, 0.55, 0.13),
                    );
                    draw_circle(lx - 40.0, ly - 28.0, 2.2, Color::new(0.6, 0.68, 0.6, 0.25));
                    draw_circle(lx + 40.0, ly + 28.0, 2.2, Color::new(0.6, 0.68, 0.6, 0.25));
                }
            }
            for ly in [y0 + 44.0, y0 + h - 44.0] {
                let mut xx = x0 + 10.0;
                while xx < x0 + w - 14.0 {
                    let stripe = ((xx - x0) / 18.0) as i32 % 2 == 0;
                    draw_rectangle(
                        xx,
                        ly,
                        18.0,
                        8.0,
                        if stripe {
                            Color::new(0.9, 0.72, 0.15, 0.5)
                        } else {
                            Color::new(0.05, 0.06, 0.05, 0.6)
                        },
                    );
                    xx += 18.0;
                }
            }
            for gx in 0..4 {
                let cx = x0 + w * (gx as f32 + 0.5) / 4.0;
                draw_rectangle(cx - 46.0, y0 + h / 2.0 - 26.0, 92.0, 52.0, Color::new(0.0, 0.0, 0.0, 0.28));
                for sl in 0..5 {
                    draw_rectangle(
                        cx - 38.0 + sl as f32 * 17.0,
                        y0 + h / 2.0 - 20.0,
                        6.0,
                        40.0,
                        alpha(accent, 0.20),
                    );
                }
            }
        }
        3 => {
            // Yermo de OBLIVION: cráteres, ceniza y grietas de lava
            for k in 0..14 {
                let fk = k as f32;
                let cx = x0 + 70.0 + hash01(fk * 4.7 + 3.0) * (w - 140.0);
                let cy = y0 + 60.0 + hash01(fk * 7.9 + 1.0) * (h - 120.0);
                let rr = 22.0 + hash01(fk * 9.3 + 5.0) * 46.0;
                draw_ellipse(cx + 4.0, cy + 5.0, rr * 1.1, rr * 0.72, 0.0, Color::new(0.06, 0.03, 0.035, 0.55));
                draw_ellipse(cx, cy, rr, rr * 0.62, 0.0, Color::new(0.10, 0.06, 0.065, 0.7));
                draw_ellipse(cx - 3.0, cy - 2.0, rr * 0.62, rr * 0.36, 0.0, Color::new(0.04, 0.02, 0.025, 0.55));
            }
            for k in 0..10 {
                let fk = k as f32;
                let mut p = vec2(
                    x0 + 50.0 + hash01(fk * 6.1) * (w - 100.0),
                    y0 + 50.0 + hash01(fk * 2.9) * (h - 100.0),
                );
                let mut ang = hash01(fk * 8.7) * TAU;
                for s in 0..4 {
                    ang += (hash01(fk * 3.3 + s as f32 * 5.7) - 0.5) * 1.3;
                    let len = 24.0 + hash01(fk * 1.7 + s as f32 * 2.9) * 30.0;
                    let np = p + vec2(ang.cos(), ang.sin()) * len;
                    draw_line(p.x, p.y, np.x, np.y, 3.0, Color::new(0.95, 0.35, 0.12, 0.20));
                    draw_line(p.x, p.y, np.x, np.y, 1.2, Color::new(1.0, 0.55, 0.2, 0.5));
                    p = np;
                }
            }
            for k in 0..26 {
                let fk = k as f32;
                let cx = x0 + hash01(fk * 5.3) * w;
                let cy = y0 + hash01(fk * 9.1) * h;
                draw_circle(cx, cy, 3.0 + hash01(fk * 2.2) * 8.0, Color::new(0.55, 0.5, 0.48, 0.07));
            }
        }
        _ => {
            // Núcleo de ETERNUM: plataforma dorada con anillos concéntricos
            let cx = x0 + w / 2.0;
            let cy = y0 + h / 2.0;
            for k in 0..6 {
                let rr = 70.0 + k as f32 * 52.0;
                draw_circle_lines(cx, cy, rr, 1.8, alpha(accent, 0.16));
                draw_circle_lines(cx, cy, rr + 8.0, 0.8, Color::new(1.0, 0.95, 0.8, 0.10));
            }
            for k in 0..12 {
                let a = k as f32 * TAU / 12.0;
                let p1 = vec2(cx + a.cos() * 70.0, cy + a.sin() * 70.0);
                let p2 = vec2(cx + a.cos() * 330.0, cy + a.sin() * 330.0);
                draw_line(p1.x, p1.y, p2.x, p2.y, 1.0, alpha(accent, 0.10));
            }
            draw_circle_lines(cx, cy, 58.0, 3.0, alpha(accent, 0.28));
            draw_circle(cx, cy, 26.0, alpha(accent, 0.16));
        }
    }

    // Aceras, bordillos y muro perimetral
    let sidewalk = 24.0;
    draw_rectangle(x0, y0, w, sidewalk, walk);
    draw_rectangle(x0, y0 + h - sidewalk, w, sidewalk, walk);
    for i in 0..40 {
        let bx = x0 + i as f32 * (w / 40.0);
        draw_line(bx, y0, bx, y0 + sidewalk, 1.0, Color::new(0.0, 0.0, 0.0, 0.22));
        draw_line(bx + 13.0, y0 + h - sidewalk, bx + 13.0, y0 + h, 1.0, Color::new(0.0, 0.0, 0.0, 0.22));
    }
    draw_rectangle(x0, y0 + sidewalk, w, 4.0, curb);
    draw_rectangle(x0, y0 + h - sidewalk - 4.0, w, 4.0, curb);
    draw_rectangle(x0, y0 + sidewalk + 4.0, w, 3.0, Color::new(0.0, 0.0, 0.0, 0.35));
    draw_rectangle(x0, y0 + h - sidewalk - 7.0, w, 3.0, Color::new(0.0, 0.0, 0.0, 0.35));
    draw_rectangle(x0, y0, w, 10.0, Color::new(0.0, 0.0, 0.0, 0.28));
    draw_rectangle(x0, y0, 10.0, h, Color::new(0.0, 0.0, 0.0, 0.22));
    draw_rectangle(x0 + w - 8.0, y0, 8.0, h, Color::new(0.0, 0.0, 0.0, 0.18));
    let wall_col = rgb(0.075, 0.085, 0.105);
    draw_rectangle_lines(x0 - 4.0, y0 - 4.0, w + 8.0, h + 8.0, 6.0, wall_col);
    draw_rectangle_lines(x0 - 1.0, y0 - 1.0, w + 2.0, h + 2.0, 2.0, alpha(accent, 0.28));
    let mut rx = x0 + 40.0;
    while rx < x0 + w - 20.0 {
        draw_circle(rx, y0 - 4.0, 3.2, alpha(accent, 0.55));
        draw_circle(rx, y0 + h + 4.0, 3.2, alpha(accent, 0.55));
        rx += 112.0;
    }
    let mut ry = y0 + 40.0;
    while ry < y0 + h - 20.0 {
        draw_circle(x0 - 4.0, ry, 3.2, alpha(accent, 0.55));
        draw_circle(x0 + w + 4.0, ry, 3.2, alpha(accent, 0.55));
        ry += 112.0;
    }
}

fn draw_arena_bg_nexus(off: Vec2) {
    let ox = off.x;
    let oy = off.y;
    let w = PLAY_X1 - PLAY_X0;
    let h = PLAY_Y1 - PLAY_Y0;
    let x0 = PLAY_X0 + ox;
    let y0 = PLAY_Y0 + oy;

    // Marco exterior / muro perimetral
    draw_rectangle(x0 - 10.0, y0 - 10.0, w + 20.0, h + 20.0, rgb(0.035, 0.04, 0.05));
    draw_rectangle(x0 - 10.0, y0 - 10.0, w + 20.0, h + 20.0, rgb(0.055, 0.062, 0.075));

    // Asfalto base
    draw_rectangle(x0, y0, w, h, rgb(0.118, 0.128, 0.145));

    // Bandas de rodadura / desgaste del asfalto
    for i in 0..16 {
        let fi = i as f32;
        let by = y0 + h * (fi + 0.5) / 16.0;
        let dark = if i % 2 == 0 { 0.035 } else { 0.0 };
        if dark > 0.0 {
            draw_rectangle(x0, by - h / 32.0, w, h / 16.0, Color::new(0.0, 0.0, 0.0, dark));
        }
    }
    // Variación de tono a lo ancho
    for i in 0..10 {
        let fi = i as f32;
        let bx = x0 + w * fi / 10.0;
        let a = 0.03 + 0.04 * hash01(fi * 5.1);
        draw_rectangle(bx, y0, w / 10.0, h, Color::new(0.32, 0.36, 0.42, a));
    }

    // Aceras superior e inferior
    let sidewalk = 24.0;
    let sw_col = rgb(0.205, 0.212, 0.228);
    draw_rectangle(x0, y0, w, sidewalk, sw_col);
    draw_rectangle(x0, y0 + h - sidewalk, w, sidewalk, sw_col);
    for i in 0..40 {
        let bx = x0 + i as f32 * (w / 40.0);
        draw_line(bx, y0, bx, y0 + sidewalk, 1.0, Color::new(0.0, 0.0, 0.0, 0.22));
        draw_line(bx + 13.0, y0 + h - sidewalk, bx + 13.0, y0 + h, 1.0, Color::new(0.0, 0.0, 0.0, 0.22));
    }
    // Bordillos
    let curb = rgb(0.36, 0.37, 0.39);
    draw_rectangle(x0, y0 + sidewalk, w, 4.0, curb);
    draw_rectangle(x0, y0 + h - sidewalk - 4.0, w, 4.0, curb);
    draw_rectangle(x0, y0 + sidewalk + 4.0, w, 3.0, Color::new(0.0, 0.0, 0.0, 0.35));
    draw_rectangle(x0, y0 + h - sidewalk - 7.0, w, 3.0, Color::new(0.0, 0.0, 0.0, 0.35));

    // Línea central amarilla discontinua
    let ymid = y0 + h * 0.5;
    let mut lx = x0 + 26.0;
    while lx < x0 + w - 40.0 {
        draw_rectangle(lx, ymid - 3.0, 44.0, 6.0, Color::new(0.95, 0.78, 0.22, 0.42));
        lx += 76.0;
    }
    // Líneas blancas de borde de calzada
    for ly in [y0 + sidewalk + 20.0, y0 + h - sidewalk - 22.0] {
        let mut xx = x0 + 18.0;
        while xx < x0 + w - 24.0 {
            let seg = ((xx - x0) % 180.0).min(110.0);
            draw_rectangle(xx, ly, seg.min(x0 + w - 24.0 - xx), 3.0, Color::new(0.85, 0.87, 0.9, 0.16));
            xx += 180.0;
        }
    }

    // Pasos de cebra desgastados a izquierda y derecha
    for cx in [x0 + 64.0, x0 + w - 126.0] {
        let mut sy = y0 + sidewalk + 18.0;
        while sy < y0 + h - sidewalk - 20.0 {
            draw_rectangle(cx, sy, 62.0, 18.0, Color::new(0.85, 0.87, 0.9, 0.13));
            sy += 34.0;
        }
    }
    // Marcas de neumáticos
    for (ty, tx) in [(ymid - 74.0, x0 + 190.0), (ymid + 68.0, x0 + w * 0.52)] {
        draw_rectangle(tx, ty, 420.0, 5.0, Color::new(0.02, 0.02, 0.025, 0.28));
    }

    // Grietas procedurales
    for k in 0..18 {
        let fk = k as f32;
        let mut p = vec2(
            x0 + 50.0 + hash01(fk * 3.7 + 1.0) * (w - 100.0),
            y0 + 40.0 + hash01(fk * 8.3 + 2.0) * (h - 80.0),
        );
        let mut ang = hash01(fk * 5.9 + 3.0) * TAU;
        let segs = 4 + (k % 3);
        for s in 0..segs {
            let fs = s as f32;
            ang += (hash01(fk * 13.1 + fs * 7.7) - 0.5) * 1.15;
            let len = 16.0 + hash01(fk * 2.3 + fs * 5.1) * 24.0;
            let np = p + vec2(ang.cos(), ang.sin()) * len;
            draw_line(p.x, p.y, np.x, np.y, 1.6, Color::new(0.015, 0.018, 0.022, 0.62));
            draw_line(p.x + 1.0, p.y + 1.0, np.x + 1.0, np.y + 1.0, 0.8, Color::new(0.45, 0.48, 0.52, 0.16));
            if s == 1 {
                let ba = ang + 0.95;
                let bl = len * 0.65;
                draw_line(
                    np.x,
                    np.y,
                    np.x + ba.cos() * bl,
                    np.y + ba.sin() * bl,
                    1.2,
                    Color::new(0.015, 0.018, 0.022, 0.5),
                );
            }
            p = np;
        }
    }

    // Sombra interior del muro
    draw_rectangle(x0, y0, w, 10.0, Color::new(0.0, 0.0, 0.0, 0.28));
    draw_rectangle(x0, y0, 10.0, h, Color::new(0.0, 0.0, 0.0, 0.22));
    draw_rectangle(x0 + w - 8.0, y0, 8.0, h, Color::new(0.0, 0.0, 0.0, 0.18));

    // Muro perimetral metálico
    let wall_col = rgb(0.075, 0.085, 0.105);
    let wall_hi = alpha(cyan(), 0.22);
    draw_rectangle_lines(x0 - 4.0, y0 - 4.0, w + 8.0, h + 8.0, 6.0, wall_col);
    draw_rectangle_lines(x0 - 1.0, y0 - 1.0, w + 2.0, h + 2.0, 2.0, wall_hi);
    // Remaches / postes
    let mut rx = x0 + 40.0;
    while rx < x0 + w - 20.0 {
        draw_circle(rx, y0 - 4.0, 3.2, rgb(0.16, 0.18, 0.21));
        draw_circle(rx, y0 + h + 4.0, 3.2, rgb(0.16, 0.18, 0.21));
        rx += 112.0;
    }
    let mut ry = y0 + 40.0;
    while ry < y0 + h - 20.0 {
        draw_circle(x0 - 4.0, ry, 3.2, rgb(0.16, 0.18, 0.21));
        draw_circle(x0 + w + 4.0, ry, 3.2, rgb(0.16, 0.18, 0.21));
        ry += 112.0;
    }
    // Esquinas con franjas de peligro
    for (cx, cy) in [
        (x0 - 4.0, y0 - 4.0),
        (x0 + w - 30.0, y0 - 4.0),
        (x0 - 4.0, y0 + h - 8.0),
        (x0 + w - 30.0, y0 + h - 8.0),
    ] {
        for k in 0..6 {
            let col = if k % 2 == 0 { rgb(0.95, 0.75, 0.15) } else { rgb(0.06, 0.06, 0.07) };
            draw_rectangle(cx + k as f32 * 5.5, cy, 5.5, 12.0, col);
        }
    }
}

fn draw_decals(g: &Game, off: Vec2) {
    // Paleta de escombros y manchas según la zona: (tornillo A/B/luz,
    // mancha oscura/brillo, bloque A/B/luz, varilla oxidada).
    let (bolt_a, bolt_b, bolt_c, stain_a, stain_b, slab_a, slab_b, slab_c, rod) = match g.zone {
        0 => (
            rgb(0.34, 0.37, 0.42),
            rgb(0.27, 0.29, 0.33),
            rgb(0.5, 0.53, 0.58),
            Color::new(0.015, 0.02, 0.025, 0.27),
            Color::new(0.28, 0.36, 0.45, 0.10),
            rgb(0.3, 0.31, 0.33),
            rgb(0.37, 0.38, 0.4),
            rgb(0.24, 0.25, 0.27),
            rgb(0.42, 0.22, 0.14),
        ),
        1 => (
            rgb(0.62, 0.63, 0.68),
            rgb(0.48, 0.5, 0.55),
            rgb(0.8, 0.78, 0.72),
            Color::new(0.03, 0.04, 0.07, 0.20),
            Color::new(0.7, 0.78, 0.9, 0.08),
            rgb(0.5, 0.52, 0.57),
            rgb(0.63, 0.64, 0.68),
            rgb(0.37, 0.39, 0.44),
            rgb(0.62, 0.5, 0.25),
        ),
        2 => (
            rgb(0.3, 0.36, 0.3),
            rgb(0.22, 0.27, 0.22),
            rgb(0.48, 0.55, 0.48),
            Color::new(0.015, 0.02, 0.015, 0.35),
            Color::new(0.35, 0.48, 0.3, 0.10),
            rgb(0.24, 0.28, 0.24),
            rgb(0.35, 0.4, 0.34),
            rgb(0.17, 0.2, 0.17),
            rgb(0.62, 0.4, 0.15),
        ),
        3 => (
            rgb(0.3, 0.2, 0.19),
            rgb(0.2, 0.13, 0.12),
            rgb(0.55, 0.3, 0.22),
            Color::new(0.015, 0.01, 0.01, 0.38),
            Color::new(0.5, 0.18, 0.1, 0.10),
            rgb(0.22, 0.14, 0.13),
            rgb(0.33, 0.2, 0.17),
            rgb(0.15, 0.095, 0.095),
            rgb(0.72, 0.28, 0.12),
        ),
        _ => (
            rgb(0.48, 0.38, 0.18),
            rgb(0.34, 0.27, 0.12),
            rgb(0.8, 0.66, 0.32),
            Color::new(0.05, 0.035, 0.01, 0.25),
            Color::new(0.85, 0.7, 0.35, 0.09),
            rgb(0.36, 0.29, 0.15),
            rgb(0.49, 0.39, 0.2),
            rgb(0.25, 0.19, 0.1),
            rgb(0.75, 0.58, 0.22),
        ),
    };
    for d in &g.decals {
        let p = d.pos + off;
        if p.x < PLAY_X0 || p.x > PLAY_X1 || p.y < PLAY_Y0 || p.y > PLAY_Y1 {
            continue;
        }
        match d.kind {
            0 => {
                // Pequeños tornillos y escombros metálicos
                orect(p, d.size * 1.6, d.size * 0.7, d.rot, bolt_a);
                orect(p + vec2(4.0, 2.5), d.size, d.size * 0.55, d.rot + 0.7, bolt_b);
                draw_circle(p.x - 3.0, p.y - 1.0, d.size * 0.22, bolt_c);
            }
            1 => {
                // Manchas de aceite / charcos
                draw_ellipse(p.x, p.y, d.size * 1.9, d.size * 1.15, d.rot, stain_a);
                draw_ellipse(
                    p.x - 3.0,
                    p.y - 2.0,
                    d.size * 1.2,
                    d.size * 0.55,
                    d.rot - 0.3,
                    stain_b,
                );
            }
            _ => {
                // Bloques de hormigón / escombros
                draw_ellipse(p.x + 5.0, p.y + 8.0, d.size * 1.25, d.size * 0.7, d.rot, Color::new(0.0, 0.0, 0.0, 0.3));
                orect(p, d.size * 1.45, d.size * 0.82, d.rot, slab_a);
                orect(
                    p + vec2(6.0, -5.0),
                    d.size * 0.9,
                    d.size * 0.55,
                    d.rot - 0.45,
                    slab_b,
                );
                orect(
                    p + vec2(-7.0, 5.0),
                    d.size * 0.62,
                    d.size * 0.42,
                    d.rot + 0.5,
                    slab_c,
                );
                // Varilla de acero oxidada
                let a = p + vec2(-d.size * 0.45, -d.size * 0.2);
                let b = p + vec2(d.size * 0.38, d.size * 0.25);
                draw_line(a.x, a.y, b.x, b.y, 2.0, rod);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// ZERO: robot humanoide
// ---------------------------------------------------------------------------

fn draw_weapon_model(center: Vec2, ang: f32, w: WeaponKind, recoil: f32) {
    let dark = rgb(0.11, 0.13, 0.16);
    let steel = rgb(0.38, 0.43, 0.5);
    let col = w.color();
    match w {
        WeaponKind::PulseRifle => {
            draw_line(
                rp(center, ang, 12.0 - recoil, 0.0).x,
                rp(center, ang, 12.0 - recoil, 0.0).y,
                rp(center, ang, 31.0 - recoil, 0.0).x,
                rp(center, ang, 31.0 - recoil, 0.0).y,
                6.5,
                dark,
            );
            draw_line(
                rp(center, ang, 16.0 - recoil, 0.0).x,
                rp(center, ang, 16.0 - recoil, 0.0).y,
                rp(center, ang, 29.0 - recoil, 0.0).x,
                rp(center, ang, 29.0 - recoil, 0.0).y,
                2.6,
                col,
            );
            orect(rp(center, ang, 20.0 - recoil, 2.6), 11.0, 3.0, ang, steel);
        }
        WeaponKind::Smg => {
            let a = rp(center, ang, 11.0 - recoil, 0.0);
            let b = rp(center, ang, 25.0 - recoil, 0.0);
            draw_line(a.x, a.y, b.x, b.y, 7.0, dark);
            draw_line(
                rp(center, ang, 13.0 - recoil, -1.5).x,
                rp(center, ang, 13.0 - recoil, -1.5).y,
                rp(center, ang, 24.0 - recoil, -1.5).x,
                rp(center, ang, 24.0 - recoil, -1.5).y,
                2.2,
                col,
            );
            // Cargador
            let m = rp(center, ang, 15.0 - recoil, 3.5);
            orect(m, 5.0, 9.0, ang + 0.18, steel);
        }
        WeaponKind::Shotgun => {
            let a = rp(center, ang, 11.0 - recoil, 0.0);
            let b = rp(center, ang, 29.0 - recoil, 0.0);
            draw_line(a.x, a.y, b.x, b.y, 8.5, dark);
            let a2 = rp(center, ang, 12.0 - recoil, -3.2);
            let b2 = rp(center, ang, 27.0 - recoil, -3.2);
            draw_line(a2.x, a2.y, b2.x, b2.y, 3.0, col);
            let a3 = rp(center, ang, 12.0 - recoil, 3.2);
            let b3 = rp(center, ang, 27.0 - recoil, 3.2);
            draw_line(a3.x, a3.y, b3.x, b3.y, 3.0, col);
            orect(rp(center, ang, 17.0 - recoil, 0.0), 10.0, 9.0, ang, steel);
        }
        WeaponKind::Railgun => {
            let a = rp(center, ang, 10.0 - recoil, 0.0);
            let b = rp(center, ang, 39.0 - recoil, 0.0);
            draw_line(a.x, a.y, b.x, b.y, 7.5, dark);
            let a2 = rp(center, ang, 14.0 - recoil, -2.6);
            let b2 = rp(center, ang, 39.0 - recoil, -2.6);
            draw_line(a2.x, a2.y, b2.x, b2.y, 2.0, col);
            let a3 = rp(center, ang, 14.0 - recoil, 2.6);
            let b3 = rp(center, ang, 39.0 - recoil, 2.6);
            draw_line(a3.x, a3.y, b3.x, b3.y, 2.0, col);
            draw_circle(
                rp(center, ang, 20.0 - recoil, 0.0).x,
                rp(center, ang, 20.0 - recoil, 0.0).y,
                3.4,
                col,
            );
        }
        WeaponKind::Minigun => {
            // Tambor y cuerpo
            orect(rp(center, ang, 16.0 - recoil, 0.0), 13.0, 15.0, ang, dark);
            orect(rp(center, ang, 20.0 - recoil, 0.0), 8.0, 11.0, ang, steel);
            orect(rp(center, ang, 13.0 - recoil, 5.5), 6.0, 7.0, ang, steel);
            // Racimo de cañones giratorio
            let spin = (recoil * 0.0) + 0.0;
            for k in 0..3 {
                let off = (k as f32 - 1.0) * 3.4;
                let a = rp(center, ang + spin, 23.0 - recoil, off);
                let b = rp(center, ang + spin, 34.0 - recoil, off);
                draw_line(a.x, a.y, b.x, b.y, 3.0, if k == 1 { col } else { rgb(0.62, 0.68, 0.74) });
            }
            draw_circle(
                rp(center, ang, 35.0 - recoil, 0.0).x,
                rp(center, ang, 35.0 - recoil, 0.0).y,
                3.0,
                col,
            );
        }
        WeaponKind::Flamethrower => {
            // Cañón corto y ancho con boquilla
            let a = rp(center, ang, 10.0 - recoil, 0.0);
            let b = rp(center, ang, 27.0 - recoil, 0.0);
            draw_line(a.x, a.y, b.x, b.y, 9.5, dark);
            orect(rp(center, ang, 18.0 - recoil, 0.0), 8.0, 12.0, ang, steel);
            let tip = rp(center, ang, 29.0 - recoil, 0.0);
            draw_circle(tip.x, tip.y, 5.2, col);
            draw_circle(tip.x, tip.y, 2.4, rgb(1.0, 0.86, 0.45));
            // Tanque de combustible lateral
            let tank = rp(center, ang, 15.0 - recoil, 7.0);
            orect(tank, 12.0, 5.5, ang, rgb(0.45, 0.25, 0.12));
            orect(rp(center, ang, 15.0 - recoil, 7.0), 4.0, 2.4, ang, col);
        }
        WeaponKind::ArcCaster => {
            // Varilla con bobina y horquilla
            let a = rp(center, ang, 9.0 - recoil, 0.0);
            let b = rp(center, ang, 32.0 - recoil, 0.0);
            draw_line(a.x, a.y, b.x, b.y, 5.5, dark);
            for t in [15.0f32, 19.5, 24.0] {
                let c = rp(center, ang, t - recoil, 0.0);
                draw_circle(c.x, c.y, 4.2, steel);
                draw_circle(c.x, c.y, 2.0, col);
            }
            let base = rp(center, ang, 31.0 - recoil, 0.0);
            let forked = 6.5;
            let fa = rp(center, ang, 31.0 - recoil, -forked);
            let fb = rp(center, ang, 31.0 - recoil, forked);
            let fa2 = rp(center, ang, 39.0 - recoil, -forked * 0.8);
            let fb2 = rp(center, ang, 39.0 - recoil, forked * 0.8);
            draw_line(fa.x, fa.y, fa2.x, fa2.y, 3.0, steel);
            draw_line(fb.x, fb.y, fb2.x, fb2.y, 3.0, steel);
            draw_line(base.x, base.y, fa.x, fa.y, 2.6, steel);
            draw_line(base.x, base.y, fb.x, fb.y, 2.6, steel);
            draw_circle(
                rp(center, ang, 35.0 - recoil, 0.0).x,
                rp(center, ang, 35.0 - recoil, 0.0).y,
                4.0,
                alpha(col, 0.35),
            );
            draw_circle(
                rp(center, ang, 35.0 - recoil, 0.0).x,
                rp(center, ang, 35.0 - recoil, 0.0).y,
                2.0,
                rgb(0.92, 0.96, 1.0),
            );
        }
        WeaponKind::PlasmaCannon => {
            // Cañón grueso con anillos de plasma
            let a = rp(center, ang, 9.0 - recoil, 0.0);
            let b = rp(center, ang, 31.0 - recoil, 0.0);
            draw_line(a.x, a.y, b.x, b.y, 13.0, dark);
            orect(rp(center, ang, 16.0 - recoil, 0.0), 12.0, 15.0, ang, steel);
            for t in [21.0f32, 28.0] {
                orect(rp(center, ang, t - recoil, 0.0), 4.0, 11.0, ang, col);
            }
            let muzzle = rp(center, ang, 33.0 - recoil, 0.0);
            draw_circle(muzzle.x, muzzle.y, 6.0, alpha(col, 0.35));
            draw_circle(muzzle.x, muzzle.y, 3.6, col);
            draw_circle(muzzle.x, muzzle.y, 1.6, rgb(0.96, 0.9, 1.0));
        }
    }
}

fn draw_zero(p: &Player, off: Vec2) {
    let pos = p.pos + off;
    let ang = p.facing.y.atan2(p.facing.x);
    let blink = if p.invuln > 0.0 && p.dash_timer <= 0.0 {
        if ((p.invuln * 22.0) as i32) % 2 == 0 { 0.55 } else { 0.95 }
    } else {
        1.0
    };
    let a = |c: Color| alpha(c, blink);

    // Sombra
    draw_ellipse(pos.x + 4.0, pos.y + 8.0, 27.0, 15.0, ang, Color::new(0.0, 0.0, 0.0, 0.36));
    // Estela de dash
    if p.dash_timer > 0.0 {
        for i in 1..=4 {
            let ghost = pos - p.dash_dir * (i as f32 * 11.0);
            draw_circle(ghost.x, ghost.y, 13.0 - i as f32 * 2.0, alpha(cyan(), 0.16 / i as f32));
        }
    }

    let armor = a(rgb(0.48, 0.56, 0.64));
    let armor_dark = a(rgb(0.24, 0.29, 0.35));
    let armor_hi = a(rgb(0.74, 0.83, 0.9));
    let joint = a(rgb(0.13, 0.15, 0.18));
    let glow = a(cyan());
    let stride = p.walk_phase.sin() * 5.5;
    let bob = (p.walk_phase * 2.0).sin() * 0.8;

    // Piernas (vistas desde arriba, dan zancada al caminar)
    let hip_l = rp(pos, ang, -4.0, -6.0);
    let hip_r = rp(pos, ang, -4.0, 6.0);
    let foot_l = rp(pos, ang, -9.0 + stride, -8.5);
    let foot_r = rp(pos, ang, -9.0 - stride, 8.5);
    limb(hip_l, foot_l, 8.0, joint);
    limb(hip_r, foot_r, 8.0, joint);
    // Botas / espinilleras
    let shin_l = rp(pos, ang, -6.5 + stride * 0.5, -7.6);
    let shin_r = rp(pos, ang, -6.5 - stride * 0.5, 7.6);
    limb(shin_l, foot_l, 6.0, armor_dark);
    limb(shin_r, foot_r, 6.0, armor_dark);
    draw_circle(foot_l.x, foot_l.y, 4.8, armor);
    draw_circle(foot_r.x, foot_r.y, 4.8, armor);

    // Mochila / propulsor
    let pack = rp(pos, ang, -8.0, 0.0 + bob);
    orect(pack, 9.0, 17.0, ang, joint);
    orect(rp(pos, ang, -11.0, 0.0 + bob), 4.0, 8.0, ang, armor_dark);
    if p.dash_timer > 0.0 {
        let thr = rp(pos, ang, -14.0, 0.0 + bob);
        draw_circle(thr.x, thr.y, 5.5, alpha(cyan(), 0.8));
        draw_circle(thr.x, thr.y, 2.8, Color::new(1.0, 1.0, 1.0, 0.9));
    }

    // Torso blindado
    let torso = rp(pos, ang, 0.0, 0.0 + bob);
    orect(torso, 25.0, 23.0, ang, joint);
    orect(torso, 22.0, 19.5, ang, armor);
    orect(rp(pos, ang, 2.0, 0.0 + bob), 13.0, 12.0, ang, armor_dark);
    // Placa pectoral y núcleo
    orect(rp(pos, ang, 4.0, 0.0 + bob), 5.0, 13.0, ang, armor_hi);
    let core = rp(pos, ang, 3.0, 0.0 + bob);
    draw_circle(core.x, core.y, 7.0, alpha(cyan(), 0.22));
    draw_circle(core.x, core.y, 4.2, glow);
    draw_circle(core.x, core.y, 2.0, Color::new(1.0, 1.0, 1.0, 0.85));
    // Hombreras
    for side in [-1.0f32, 1.0] {
        let sh = rp(pos, ang, 2.0, side * 11.5 + bob);
        draw_circle(sh.x, sh.y, 6.4, joint);
        draw_circle(sh.x, sh.y, 5.0, armor_hi);
        draw_circle(sh.x, sh.y, 2.0, armor_dark);
    }

    // Cabeza y visor
    let head = rp(pos, ang, 4.0, 0.0 + bob);
    draw_circle(head.x, head.y, 8.6, joint);
    draw_circle(head.x, head.y, 7.2, armor_hi);
    // Visor en la parte delantera de la cabeza
    let v1 = rp(pos, ang, 8.6, -4.6 + bob);
    let v2 = rp(pos, ang, 8.6, 4.6 + bob);
    draw_line(v1.x, v1.y, v2.x, v2.y, 4.6, joint);
    draw_line(v1.x, v1.y, v2.x, v2.y, 2.6, alpha(cyan(), 0.95));
    // Antena
    let ant0 = rp(pos, ang, 1.0, 5.0 + bob);
    let ant1 = rp(pos, ang, -3.0, 8.5 + bob);
    draw_line(ant0.x, ant0.y, ant1.x, ant1.y, 1.6, armor_dark);
    draw_circle(ant1.x, ant1.y, 1.8, a(orange()));

    // Brazos sujetando el arma
    let recoil = if p.muzzle_flash > 0.0 { 2.2 } else { 0.0 };
    for side in [-1.0f32, 1.0] {
        let sh = rp(pos, ang, 4.0, side * 11.0 + bob);
        let elbow = rp(pos, ang, 12.0, side * 9.5 + bob);
        let hand = rp(pos, ang, 19.0 - recoil, side * 2.6 + bob);
        limb(sh, elbow, 6.2, joint);
        limb(elbow, hand, 5.6, armor);
        draw_circle(elbow.x, elbow.y, 3.2, armor_dark);
        draw_circle(hand.x, hand.y, 3.3, armor_hi);
    }

    // Arma visible: la última adquirida
    if let Some(&w) = p.weapons.last() {
        draw_weapon_model(pos + vec2(0.0, bob), ang, w, recoil);
        // Fogonazo
        if p.muzzle_flash > 0.0 {
            let muzzle = rp(pos, ang, 37.0 - recoil, 0.0 + bob);
            let col = w.color();
            draw_circle(muzzle.x, muzzle.y, 11.0, alpha(col, 0.35));
            draw_circle(muzzle.x, muzzle.y, 6.5, alpha(yellow(), 0.9));
            draw_circle(muzzle.x, muzzle.y, 3.0, Color::new(1.0, 1.0, 1.0, 0.95));
            let tip = rp(pos, ang, 48.0 - recoil, 0.0 + bob);
            draw_line(muzzle.x, muzzle.y, tip.x, tip.y, 3.0, alpha(col, 0.65));
        }
    }

    // Golpe recibido
    if p.hit_flash > 0.0 {
        draw_circle(pos.x, pos.y, 22.0, alpha(red(), 0.35 * p.hit_flash));
    }
}

// ---------------------------------------------------------------------------
// Enemigos, jefe, proyectiles y efectos
// ---------------------------------------------------------------------------

fn draw_enemy_health(e: &Enemy, pos: Vec2) {
    if e.hp >= e.max_hp || e.hp <= 0.0 {
        return;
    }
    let w = (e.radius * 2.2).max(30.0);
    let x = pos.x - w / 2.0;
    let y = pos.y - e.radius - 13.0;
    draw_rectangle(x, y, w, 4.0, Color::new(0.0, 0.0, 0.0, 0.65));
    draw_rectangle(x, y, w * (e.hp / e.max_hp).clamp(0.0, 1.0), 4.0, red());
}

fn draw_drone(e: &Enemy, pos: Vec2) {
    let r = e.radius;
    draw_ellipse(pos.x + 3.0, pos.y + 6.0, r * 1.25, r * 0.6, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
    let tilt = (e.wobble * 4.0).sin() * 0.22;
    // Brazos y rotores
    for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let arm_end = pos + vec2(sx * r * 0.95, sy * r * 0.95).rotate(Vec2::from_angle(tilt));
        draw_line(pos.x, pos.y, arm_end.x, arm_end.y, 3.2, rgb(0.22, 0.24, 0.28));
        draw_circle(arm_end.x, arm_end.y, r * 0.42, Color::new(0.55, 0.6, 0.68, 0.25));
        draw_circle_lines(arm_end.x, arm_end.y, r * 0.42, 2.0, Color::new(0.72, 0.78, 0.86, 0.55));
        let blur_ang = e.wobble * 24.0 + sx + sy;
        let bl = arm_end + vec2(blur_ang.cos(), blur_ang.sin()) * r * 0.36;
        draw_line(arm_end.x, arm_end.y, bl.x, bl.y, 2.0, rgb(0.55, 0.6, 0.68));
    }
    // Cuerpo
    draw_circle(pos.x, pos.y, r * 0.82, rgb(0.12, 0.14, 0.18));
    draw_circle(pos.x, pos.y, r * 0.66, rgb(0.3, 0.34, 0.4));
    draw_circle(pos.x - 2.0, pos.y - 2.0, r * 0.36, rgb(0.48, 0.53, 0.62));
    // Lente roja
    draw_circle(pos.x, pos.y, r * 0.42, Color::new(1.0, 0.15, 0.2, 0.32));
    draw_circle(pos.x, pos.y, r * 0.26, red());
    draw_circle(pos.x - 1.5, pos.y - 1.5, r * 0.1, Color::new(1.0, 0.85, 0.85, 0.95));
    if e.hit_flash > 0.0 {
        draw_circle(pos.x, pos.y, r * 0.85, Color::new(1.0, 1.0, 1.0, 0.55 * e.hit_flash));
    }
}

fn draw_sentinel(e: &Enemy, pos: Vec2) {
    let r = e.radius;
    let step = e.wobble * 6.0;
    draw_ellipse(pos.x + 4.0, pos.y + 9.0, r * 1.35, r * 0.72, 0.0, Color::new(0.0, 0.0, 0.0, 0.34));
    // Piernas pesadas
    for side in [-1.0f32, 1.0] {
        let ph = step + if side > 0.0 { PI } else { 0.0 };
        let lift = ph.sin() * 3.2;
        let hip = pos + vec2(-r * 0.25, side * r * 0.5);
        let foot = pos + vec2(-r * 0.35 + ph.cos() * 3.0, side * (r * 0.72) + lift);
        limb(hip, foot, 8.0, rgb(0.16, 0.18, 0.22));
        draw_circle(foot.x, foot.y, 5.5, rgb(0.28, 0.31, 0.36));
    }
    // Chasis octogonal blindado
    draw_poly(pos.x, pos.y, 8, r * 1.1, e.wobble * 0.2, rgb(0.15, 0.17, 0.21));
    draw_poly(pos.x, pos.y, 8, r * 0.92, e.wobble * 0.2, rgb(0.4, 0.44, 0.5));
    draw_poly(pos.x, pos.y, 8, r * 0.72, e.wobble * 0.2 + PI / 8.0, rgb(0.27, 0.3, 0.36));
    // Placas de blindaje
    for side in [-1.0f32, 1.0] {
        let sp = pos + vec2(0.0, side * r * 0.86);
        orect(sp, r * 0.95, r * 0.5, side * 0.15, rgb(0.5, 0.55, 0.62));
        draw_circle(sp.x, sp.y, 2.6, rgb(0.2, 0.22, 0.26));
    }
    // Núcleo rojo
    draw_circle(pos.x, pos.y, r * 0.52, Color::new(1.0, 0.2, 0.2, 0.25));
    draw_circle(pos.x, pos.y, r * 0.34, red());
    draw_circle(pos.x, pos.y, r * 0.18, rgb(0.75, 0.8, 0.85));
    draw_line(pos.x - r * 0.75, pos.y, pos.x - r * 0.35, pos.y, 2.4, rgb(0.18, 0.2, 0.24));
    if e.hit_flash > 0.0 {
        draw_circle(pos.x, pos.y, r * 1.05, Color::new(1.0, 1.0, 1.0, 0.5 * e.hit_flash));
    }
}

fn draw_shooter(e: &Enemy, pos: Vec2, player_pos: Vec2) {
    let r = e.radius;
    let to_p = player_pos - pos;
    let aim = to_p.y.atan2(to_p.x);
    // Orugas
    draw_ellipse(pos.x + 3.0, pos.y + 6.0, r * 1.5, r * 0.8, aim, Color::new(0.0, 0.0, 0.0, 0.32));
    orect(pos, r * 2.0, r * 1.5, aim, rgb(0.12, 0.13, 0.16));
    orect(pos, r * 1.7, r * 1.2, aim, rgb(0.29, 0.32, 0.38));
    // Orugas laterales
    for side in [-1.0f32, 1.0] {
        let p = rp(pos, aim, 0.0, side * r * 0.78);
        draw_line(
            rp(p, aim, -r * 0.72, 0.0).x,
            rp(p, aim, -r * 0.72, 0.0).y,
            rp(p, aim, r * 0.72, 0.0).x,
            rp(p, aim, r * 0.72, 0.0).y,
            5.0,
            rgb(0.08, 0.09, 0.11),
        );
    }
    // Torreta y cañón
    draw_circle(pos.x, pos.y, r * 0.68, rgb(0.4, 0.44, 0.5));
    draw_circle(pos.x, pos.y, r * 0.46, rgb(0.2, 0.22, 0.27));
    let b0 = rp(pos, aim, r * 0.3, 0.0);
    let b1 = rp(pos, aim, r * 1.55, 0.0);
    draw_line(b0.x, b0.y, b1.x, b1.y, 6.2, rgb(0.14, 0.16, 0.2));
    draw_line(b0.x, b0.y, b1.x, b1.y, 2.4, rgb(0.58, 0.63, 0.7));
    // Lente naranja
    let lens = rp(pos, aim, r * 0.18, 0.0);
    draw_circle(lens.x, lens.y, r * 0.34, Color::new(1.0, 0.55, 0.15, 0.3));
    draw_circle(lens.x, lens.y, r * 0.2, orange());
    if e.hit_flash > 0.0 {
        draw_circle(pos.x, pos.y, r * 1.1, Color::new(1.0, 1.0, 1.0, 0.5 * e.hit_flash));
    }
}

fn draw_kamikaze(e: &Enemy, pos: Vec2) {
    let r = e.radius;
    let pulse = 0.5 + 0.5 * (e.wobble * 14.0).sin();
    // Halo inestable
    draw_circle(pos.x, pos.y, r * 1.7, alpha(red(), 0.10 + 0.08 * pulse));
    // Pinchos
    for k in 0..6 {
        let a = e.wobble * 5.0 + k as f32 * TAU / 6.0;
        let p1 = pos + vec2(a.cos(), a.sin()) * r * 0.8;
        let p2 = pos + vec2(a.cos(), a.sin()) * r * 1.45;
        draw_line(p1.x, p1.y, p2.x, p2.y, 3.0, rgb(0.3, 0.18, 0.12));
        draw_circle(p2.x, p2.y, 2.4, orange());
    }
    // Cuerpo bomba
    draw_circle(pos.x + 3.0, pos.y + 6.0, r, Color::new(0.0, 0.0, 0.0, 0.3));
    draw_circle(pos.x, pos.y, r, rgb(0.2, 0.1, 0.08));
    draw_circle(pos.x, pos.y, r * 0.78, rgb(0.45, 0.22, 0.14));
    draw_circle(pos.x, pos.y, r * 0.5, alpha(red(), 0.35 + 0.6 * pulse));
    draw_circle(pos.x, pos.y, r * 0.28, rgb(1.0, 0.92, 0.7));
    if e.hit_flash > 0.0 {
        draw_circle(pos.x, pos.y, r * 1.1, Color::new(1.0, 1.0, 1.0, 0.5 * e.hit_flash));
    }
}

fn draw_sniper(e: &Enemy, pos: Vec2, player_pos: Vec2) {
    let r = e.radius;
    let to_p = player_pos - pos;
    let aim = to_p.y.atan2(to_p.x);
    // Láser de apuntado tenue
    let len = to_p.length().min(430.0);
    let lp = pos + vec2(aim.cos(), aim.sin()) * len;
    draw_line(pos.x, pos.y, lp.x, lp.y, 1.2, alpha(cyan(), 0.14));
    // Sombra y cuerpo alargado
    draw_ellipse(pos.x + 3.0, pos.y + 5.0, r * 1.3, r * 0.7, aim, Color::new(0.0, 0.0, 0.0, 0.32));
    orect(pos, r * 2.0, r * 1.3, aim, rgb(0.1, 0.13, 0.18));
    orect(pos, r * 1.7, r * 1.0, aim, rgb(0.24, 0.3, 0.4));
    // Cañón largo
    let b0 = rp(pos, aim, r * 0.4, 0.0);
    let b1 = rp(pos, aim, r * 2.4, 0.0);
    draw_line(b0.x, b0.y, b1.x, b1.y, 5.0, rgb(0.14, 0.18, 0.24));
    draw_line(b0.x, b0.y, b1.x, b1.y, 1.8, cyan());
    // Lente
    let lens = rp(pos, aim, r * 0.1, 0.0);
    draw_circle(lens.x, lens.y, r * 0.36, alpha(cyan(), 0.3));
    draw_circle(lens.x, lens.y, r * 0.2, cyan());
    if e.hit_flash > 0.0 {
        draw_circle(pos.x, pos.y, r * 1.1, Color::new(1.0, 1.0, 1.0, 0.5 * e.hit_flash));
    }
}

fn draw_splitter(e: &Enemy, pos: Vec2) {
    let r = e.radius;
    let pulse = 0.5 + 0.5 * (e.wobble * 3.0).sin();
    draw_ellipse(pos.x + 4.0, pos.y + 8.0, r * 1.3, r * 0.7, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
    draw_poly(pos.x, pos.y, 6, r * 1.1, e.wobble * 0.4, rgb(0.1, 0.2, 0.14));
    draw_poly(pos.x, pos.y, 6, r * 0.95, e.wobble * 0.4, rgb(0.24, 0.5, 0.34));
    draw_poly(pos.x, pos.y, 6, r * 0.7, -e.wobble * 0.5, rgb(0.16, 0.32, 0.22));
    // Núcleo doble que se separa
    let off = r * 0.22 * pulse;
    draw_circle(pos.x - off, pos.y, r * 0.26, green());
    draw_circle(pos.x + off, pos.y, r * 0.26, green());
    draw_line(pos.x, pos.y - r * 0.6, pos.x, pos.y + r * 0.6, 1.4, Color::new(0.0, 0.0, 0.0, 0.4));
    if e.hit_flash > 0.0 {
        draw_circle(pos.x, pos.y, r * 1.05, Color::new(1.0, 1.0, 1.0, 0.5 * e.hit_flash));
    }
}

/// Color representativo de cada jefe según su fase.
fn boss_color(kind: BossKind, phase2: bool) -> Color {
    match kind {
        BossKind::Nexus => {
            if phase2 {
                orange()
            } else {
                magenta()
            }
        }
        BossKind::Athena => {
            if phase2 {
                orange()
            } else {
                yellow()
            }
        }
        BossKind::Genesis => {
            if phase2 {
                orange()
            } else {
                green()
            }
        }
        BossKind::Oblivion => {
            if phase2 {
                magenta()
            } else {
                red()
            }
        }
        BossKind::Eternum => {
            if phase2 {
                orange()
            } else {
                yellow()
            }
        }
    }
}

/// Dibuja al jefe de la zona con forma propia: hexágono (NEXUS), escudo
/// (ATHENA), engranaje (GENESIS), vacío (OBLIVION) y corona solar (ETERNUM).
fn draw_boss(b: &Boss, off: Vec2, player_pos: Vec2, t: f32) {
    let pos = b.pos + off;
    let phase2 = b.hp <= b.max_hp * 0.5;
    let phase3 = b.kind == BossKind::Eternum && b.hp <= b.max_hp * 0.28;
    let main = if phase3 {
        rgb(1.0, 0.95, 0.7)
    } else {
        boss_color(b.kind, phase2)
    };
    let sec = match b.kind {
        BossKind::Nexus => {
            if phase2 {
                red()
            } else {
                cyan()
            }
        }
        BossKind::Athena => {
            if phase2 {
                red()
            } else {
                cyan()
            }
        }
        BossKind::Genesis => {
            if phase2 {
                yellow()
            } else {
                orange()
            }
        }
        BossKind::Oblivion => {
            if phase2 {
                orange()
            } else {
                purple()
            }
        }
        BossKind::Eternum => {
            if phase2 {
                cyan()
            } else {
                rgb(0.95, 0.98, 1.0)
            }
        }
    };
    let r = b.radius;
    let rot = b.rotation;
    let to_p = (player_pos + off) - pos;
    let eye_dir = if to_p.length_squared() > 1.0 {
        to_p.normalize()
    } else {
        vec2(1.0, 0.0)
    };
    let ey = eye_dir.y.atan2(eye_dir.x);

    // Aura
    for i in (1..=4).rev() {
        let rr = r + 18.0 + i as f32 * 16.0 + (t * 3.0).sin() * 3.0;
        draw_circle(pos.x, pos.y, rr, alpha(main, 0.028));
    }
    // Sombra
    draw_ellipse(pos.x + 5.0, pos.y + 13.0, r * 1.15, r * 0.7, 0.0, Color::new(0.0, 0.0, 0.0, 0.4));

    match b.kind {
        BossKind::Nexus => {
            // Anillo exterior giratorio con 8 segmentos
            for i in 0..8 {
                let a = rot + i as f32 * TAU / 8.0;
                let p = pos + vec2(a.cos(), a.sin()) * (r + 10.0);
                orect(p, 16.0, 9.0, a + PI * 0.5, rgb(0.2, 0.22, 0.28));
                orect(p, 10.0, 4.0, a + PI * 0.5, alpha(sec, 0.9));
            }
            // Cuerpo hexagonal
            draw_poly(pos.x, pos.y, 6, r * 1.12, -rot * 0.6, rgb(0.09, 0.1, 0.13));
            draw_poly(pos.x, pos.y, 6, r * 0.98, -rot * 0.6, rgb(0.24, 0.27, 0.33));
            draw_poly(pos.x, pos.y, 6, r * 0.8, -rot * 0.6 + PI / 6.0, rgb(0.36, 0.41, 0.48));
            draw_poly(pos.x, pos.y, 6, r * 0.62, -rot * 0.6, rgb(0.12, 0.14, 0.18));
            for i in 0..6 {
                let a = -rot * 0.6 + i as f32 * TAU / 6.0;
                let p1 = pos + vec2(a.cos(), a.sin()) * r * 0.64;
                let p2 = pos + vec2(a.cos(), a.sin()) * r * 0.97;
                draw_line(p1.x, p1.y, p2.x, p2.y, 2.2, alpha(sec, 0.45));
            }
            // Ojo que mira al jugador
            draw_circle(pos.x, pos.y, r * 0.5, alpha(main, 0.3));
            draw_circle(pos.x, pos.y, r * 0.38, main);
            let pupil = pos + eye_dir * r * 0.14;
            draw_circle(pupil.x, pupil.y, r * 0.2, rgb(0.05, 0.06, 0.1));
            draw_circle(pupil.x, pupil.y, r * 0.09, Color::new(1.0, 1.0, 1.0, 0.95));
            let glint = pos + eye_dir * r * 0.18 + vec2(-3.0, -3.0);
            draw_circle(glint.x, glint.y, 2.4, Color::new(1.0, 1.0, 1.0, 0.8));
            // Núcleos flotantes
            for i in 0..3 {
                let a = -rot * 1.7 + i as f32 * TAU / 3.0;
                let p = pos + vec2(a.cos(), a.sin()) * (r * 0.78);
                draw_circle(p.x, p.y, 5.0, alpha(sec, 0.85));
                draw_circle(p.x, p.y, 2.2, Color::new(1.0, 1.0, 1.0, 0.9));
            }
        }
        BossKind::Athena => {
            // Lanzas flotantes orbitando
            for i in 0..4 {
                let a = rot + i as f32 * TAU / 4.0 + PI / 4.0;
                let p = pos + vec2(a.cos(), a.sin()) * (r + 20.0);
                let tip = p + vec2(a.cos(), a.sin()) * 16.0;
                draw_line(p.x, p.y, tip.x, tip.y, 5.0, rgb(0.35, 0.33, 0.25));
                draw_line(p.x, p.y, tip.x, tip.y, 2.0, main);
                draw_circle(p.x, p.y, 4.0, alpha(sec, 0.85));
            }
            // Escudo octogonal de la ciudadela
            draw_poly(pos.x, pos.y, 8, r * 1.12, rot * 0.25, rgb(0.12, 0.12, 0.14));
            draw_poly(pos.x, pos.y, 8, r * 1.0, rot * 0.25, rgb(0.45, 0.42, 0.34));
            draw_poly(pos.x, pos.y, 8, r * 0.86, rot * 0.25 + PI / 8.0, rgb(0.75, 0.68, 0.48));
            draw_poly(pos.x, pos.y, 8, r * 0.68, rot * 0.25, rgb(0.16, 0.17, 0.22));
            orect(pos, r * 1.15, r * 0.2, rot * 0.25, alpha(main, 0.75));
            orect(pos, r * 0.2, r * 1.15, rot * 0.25, alpha(main, 0.75));
            draw_circle(pos.x, pos.y, r * 0.42, alpha(sec, 0.28));
            draw_circle(pos.x, pos.y, r * 0.3, sec);
            let pupil = pos + eye_dir * r * 0.1;
            draw_circle(pupil.x, pupil.y, r * 0.15, rgb(0.04, 0.06, 0.1));
        }
        BossKind::Genesis => {
            // Engranaje dentado con horno central
            for i in 0..10 {
                let a = rot + i as f32 * TAU / 10.0;
                let p = pos + vec2(a.cos(), a.sin()) * (r + 4.0);
                orect(p, 15.0, 12.0, a, rgb(0.2, 0.24, 0.2));
                orect(p, 9.0, 6.0, a, rgb(0.45, 0.5, 0.42));
            }
            draw_circle(pos.x, pos.y, r * 1.06, rgb(0.09, 0.11, 0.09));
            draw_circle(pos.x, pos.y, r * 0.96, rgb(0.29, 0.34, 0.29));
            draw_circle(pos.x, pos.y, r * 0.78, rgb(0.18, 0.22, 0.18));
            for i in 0..6 {
                let a = rot * 1.5 + i as f32 * TAU / 6.0;
                let p1 = pos + vec2(a.cos(), a.sin()) * r * 0.3;
                let p2 = pos + vec2(a.cos(), a.sin()) * r * 0.74;
                draw_line(p1.x, p1.y, p2.x, p2.y, 4.0, alpha(sec, 0.5));
            }
            // Horno
            draw_circle(pos.x, pos.y, r * 0.52, alpha(main, 0.28));
            draw_circle(pos.x, pos.y, r * 0.4, main);
            draw_circle(pos.x, pos.y, r * 0.24, rgb(1.0, 0.95, 0.7));
            draw_circle(pos.x, pos.y, r * 0.12, Color::new(1.0, 1.0, 1.0, 0.9));
        }
        BossKind::Oblivion => {
            // Vórtice oscuro con anillos espirales y ojo rasgado
            for k in 0..3 {
                let rr = r + 12.0 + k as f32 * 10.0;
                draw_circle_lines(
                    pos.x,
                    pos.y,
                    rr,
                    2.0,
                    alpha(if k % 2 == 0 { main } else { sec }, 0.3),
                );
            }
            for i in 0..5 {
                let a = -rot * (1.2 + i as f32 * 0.3) + i as f32 * 1.3;
                let p1 = pos + vec2(a.cos(), a.sin()) * r * 0.5;
                let p2 = pos + vec2(a.cos(), a.sin()) * (r + 24.0);
                draw_line(p1.x, p1.y, p2.x, p2.y, 3.0, alpha(sec, 0.35));
            }
            draw_poly(pos.x, pos.y, 4, r * 1.18, rot * 0.4, rgb(0.07, 0.05, 0.09));
            draw_poly(pos.x, pos.y, 4, r * 1.0, rot * 0.4, rgb(0.2, 0.12, 0.25));
            draw_circle(pos.x, pos.y, r * 0.72, rgb(0.04, 0.03, 0.06));
            draw_circle(pos.x, pos.y, r * 0.6, alpha(main, 0.2));
            orect(pos, r * 1.0, r * 0.28, ey, rgb(0.02, 0.02, 0.04));
            let pupil = pos + eye_dir * r * 0.16;
            draw_circle(pupil.x, pupil.y, r * 0.2, main);
            draw_circle(pupil.x, pupil.y, r * 0.1, rgb(1.0, 0.9, 0.85));
        }
        BossKind::Eternum => {
            // Corona solar con anillos y hexágonos concéntricos
            for k in 0..3 {
                let rr = r + 12.0 + k as f32 * 12.0;
                for i in 0..12 {
                    let a = rot * (1.4 - k as f32 * 0.3) + i as f32 * TAU / 12.0;
                    let p = pos + vec2(a.cos(), a.sin()) * rr;
                    draw_circle(
                        p.x,
                        p.y,
                        if k == 0 { 5.0 } else { 3.2 },
                        alpha(if k % 2 == 0 { main } else { sec }, 0.85),
                    );
                }
            }
            for i in 0..12 {
                let a = -rot * 0.5 + i as f32 * TAU / 12.0;
                let p1 = pos + vec2(a.cos(), a.sin()) * r * 0.9;
                let p2 = pos + vec2(a.cos(), a.sin()) * (r + 40.0);
                draw_line(p1.x, p1.y, p2.x, p2.y, 2.2, alpha(sec, 0.3));
            }
            draw_poly(pos.x, pos.y, 12, r * 1.12, -rot * 0.4, rgb(0.1, 0.08, 0.05));
            draw_poly(pos.x, pos.y, 12, r * 1.0, -rot * 0.4, rgb(0.42, 0.34, 0.2));
            draw_poly(pos.x, pos.y, 6, r * 0.84, rot * 0.6, rgb(0.62, 0.52, 0.3));
            draw_poly(pos.x, pos.y, 6, r * 0.62, -rot * 0.6, rgb(0.12, 0.1, 0.07));
            draw_circle(pos.x, pos.y, r * 0.52, alpha(main, 0.35));
            draw_circle(pos.x, pos.y, r * 0.38, main);
            draw_circle(pos.x, pos.y, r * 0.2, Color::new(1.0, 1.0, 1.0, 0.95));
            draw_circle_lines(pos.x, pos.y, r * 0.76, 2.4, alpha(sec, 0.55));
        }
    }

    if b.hit_flash > 0.0 {
        draw_circle(pos.x, pos.y, r * 1.05, Color::new(1.0, 1.0, 1.0, 0.4 * b.hit_flash));
        draw_circle_lines(pos.x, pos.y, r * 1.2 + b.hit_flash * 6.0, 2.5, alpha(sec, 0.6 * b.hit_flash));
    }
}

fn draw_pickups(g: &Game, off: Vec2) {
    for pk in &g.pickups {
        let p = pk.pos + off;
        let bob = (pk.age * 4.0 + p.x * 0.05).sin() * 2.0;
        let pp = vec2(p.x, p.y + bob);
        match pk.kind {
            PickupKind::Xp { xp, .. } => {
                let r = (5.0 + (xp * 0.42).min(4.0)).max(5.0f32);
                let ang = pk.age * 2.4;
                // Halo
                draw_circle(pp.x, pp.y, r * 2.1, alpha(cyan(), 0.14));
                // Chatarra: tuerca/diamante metálico
                draw_poly(pp.x, pp.y, 4, r * 1.35, ang, rgb(0.18, 0.24, 0.3));
                draw_poly(pp.x, pp.y, 4, r * 1.05, ang, rgb(0.72, 0.82, 0.9));
                draw_poly(pp.x, pp.y, 4, r * 0.62, ang, cyan());
                draw_circle_lines(pp.x, pp.y, r * 0.42, 1.6, Color::new(1.0, 1.0, 1.0, 0.7));
            }
            PickupKind::Med(v) => {
                let r = 9.0;
                draw_circle(pp.x, pp.y, r * 1.9, alpha(green(), 0.16));
                // Caja blanca con cruz verde
                orect(pp, r * 2.0, r * 2.0, (pk.age * 1.4).sin() * 0.15, rgb(0.86, 0.9, 0.88));
                orect(pp, r * 1.15, r * 0.38, 0.0, rgb(0.1, 0.65, 0.32));
                orect(pp, r * 0.38, r * 1.15, 0.0, rgb(0.1, 0.65, 0.32));
                let _ = v;
            }
        }
    }
}

fn draw_bullets(g: &Game, off: Vec2) {
    for b in &g.bullets {
        let p = b.pos + off;
        let speed = b.vel.length();
        let col = b.color;
        draw_circle(p.x, p.y, b.radius * 2.6, alpha(col, 0.25));
        if speed > 1.0 {
            let back = p - (b.vel / speed) * (b.radius * 4.6);
            draw_line(back.x, back.y, p.x, p.y, b.radius * 1.25, alpha(col, 0.55));
        }
        draw_circle(p.x, p.y, b.radius, col);
        draw_circle(p.x, p.y, b.radius * 0.52, Color::new(1.0, 1.0, 1.0, 0.95));
    }
    for b in &g.ebullets {
        let p = b.pos + off;
        let speed = b.vel.length();
        draw_circle(p.x, p.y, b.radius * 2.5, alpha(b.color, 0.22));
        if speed > 1.0 {
            let back = p - (b.vel / speed) * (b.radius * 3.6);
            draw_line(back.x, back.y, p.x, p.y, b.radius * 1.1, alpha(b.color, 0.6));
        }
        draw_circle(p.x, p.y, b.radius, rgb(0.16, 0.08, 0.05));
        draw_circle(p.x, p.y, b.radius * 0.78, b.color);
        draw_circle(p.x, p.y, b.radius * 0.38, Color::new(1.0, 0.95, 0.8, 0.95));
    }
}

fn draw_particles(g: &Game, off: Vec2) {
    for p in &g.particles {
        let k = (p.life / p.max_life.max(0.01)).clamp(0.0, 1.0);
        let c = alpha(p.color, p.color.a * k);
        draw_circle(p.pos.x + off.x, p.pos.y + off.y, p.radius * (0.35 + 0.65 * k), c);
    }
}

fn draw_novas(g: &Game, off: Vec2) {
    for n in &g.novas {
        let k = (n.age / n.max_age).clamp(0.0, 1.0);
        let r = n.max_radius * (0.25 + 0.75 * k);
        let p = n.pos + off;
        draw_circle(p.x, p.y, r, alpha(n.color, 0.10 * (1.0 - k)));
        draw_circle_lines(p.x, p.y, r, 5.0 * (1.0 - k * 0.6), alpha(n.color, 0.85 * (1.0 - k * 0.7)));
        draw_circle_lines(p.x, p.y, r * 0.78, 2.0, alpha(Color::new(1.0, 1.0, 1.0, 1.0), 0.35 * (1.0 - k)));
    }
}

fn draw_floaters(g: &Game, off: Vec2) {
    for f in &g.floaters {
        let k = (f.life / f.max_life.max(0.01)).clamp(0.0, 1.0);
        let c = alpha(f.color, f.color.a * k);
        let p = f.pos + off;
        let w = text_width(&g.bold, &f.text, f.size);
        text(&g.bold, &f.text, p.x - w / 2.0 + 1.5, p.y + 1.5, f.size, Color::new(0.0, 0.0, 0.0, 0.6 * k));
        text(&g.bold, &f.text, p.x - w / 2.0, p.y, f.size, c);
    }
}

impl Game {
    fn draw_world(&self, t: f32) {
        let off = if self.shake > 0.0 {
            let s = self.shake * 9.0;
            vec2(randf(-s, s), randf(-s, s))
        } else {
            Vec2::ZERO
        };

        // Fondo exterior y arena
        draw_city_backdrop(self.zone, t);
        draw_arena_bg(self.zone, off);
        draw_decals(self, off);

        // Recogibles y Nova por debajo de las entidades
        draw_pickups(self, off);
        draw_novas(self, off);

        // Enemigos
        let ppos = self.player.pos + off;
        for e in &self.enemies {
            if e.hp <= 0.0 {
                continue;
            }
            let pos = e.pos + off;
            match e.kind {
                EnemyKind::Drone => draw_drone(e, pos),
                EnemyKind::Sentinel => draw_sentinel(e, pos),
                EnemyKind::Shooter => draw_shooter(e, pos, ppos),
                EnemyKind::Kamikaze => draw_kamikaze(e, pos),
                EnemyKind::Sniper => draw_sniper(e, pos, ppos),
                EnemyKind::Splitter => draw_splitter(e, pos),
            }
            draw_enemy_health(e, pos);
        }

        // Jefe
        if let Some(b) = &self.boss {
            draw_boss(b, off, self.player.pos, t);
        }

        // Balas
        draw_bullets(self, off);

        // ZERO
        draw_zero(&self.player, off);

        // Partículas y números de daño
        draw_particles(self, off);
        draw_floaters(self, off);

        // HUD solo mientras se juega o está en pausa (las superposiciones tienen el suyo)
        if matches!(self.screen, Screen::Playing | Screen::Paused) {
            self.draw_hud(t);
        }

        // Viñeta oscura suave en los bordes
        draw_rectangle(0.0, 0.0, W, 5.0, Color::new(0.0, 0.0, 0.0, 0.35));
        draw_rectangle(0.0, H - 5.0, W, 5.0, Color::new(0.0, 0.0, 0.0, 0.35));
    }

    fn draw_hud(&self, t: f32) {
        let x0 = MARGIN;
        let y0 = HUD_TOP;
        let w = W - MARGIN * 2.0;
        let h = HUD_H - HUD_TOP;
        panel(
            x0,
            y0,
            w,
            h,
            Color::new(0.035, 0.048, 0.068, 0.97),
            alpha(cyan(), 0.32),
        );
        // Línea superior decorativa
        draw_rectangle(x0, y0, w, 2.0, alpha(cyan(), 0.55));
        draw_rectangle(x0 + 340.0, y0 + 10.0, 1.0, h - 20.0, Color::new(1.0, 1.0, 1.0, 0.08));
        draw_rectangle(x0 + 720.0, y0 + 10.0, 1.0, h - 20.0, Color::new(1.0, 1.0, 1.0, 0.08));

        // ------------------------- Izquierda: ZERO / HP / XP
        let p = &self.player;
        text(&self.bold, "ZERO", 40.0, 53.0, 21.0, cyan());
        text_right(&self.font, &format!("NV. {}", p.level), 330.0, 52.0, 16.0, Color::new(0.86, 0.9, 0.95, 0.95));

        let hp_ratio = (p.hp / p.max_hp.max(1.0)).clamp(0.0, 1.0);
        // Pulso cuando queda poca vida
        let low_pulse = if hp_ratio < 0.3 {
            0.75 + 0.25 * (t * 8.0).sin()
        } else {
            1.0
        };
        let hp_col = alpha(hp_color(hp_ratio), low_pulse);
        draw_bar(40.0, 60.0, 290.0, 18.0, hp_ratio, hp_col, rgb(0.11, 0.05, 0.06));
        // Marcas de daño cada 25%
        for i in 1..4 {
            let mx = 40.0 + 290.0 * i as f32 / 4.0;
            draw_rectangle(mx, 60.0, 1.5, 18.0, Color::new(0.0, 0.0, 0.0, 0.35));
        }
        let hp_text = format!("{:.0} / {:.0}", p.hp.ceil(), p.max_hp);
        text_centered(&self.bold, &hp_text, 40.0 + 145.0, 74.0, 13.0, Color::new(0.04, 0.05, 0.06, 0.95));

        let xp_ratio = (p.xp / p.xp_next.max(1.0)).clamp(0.0, 1.0);
        draw_bar(40.0, 83.0, 290.0, 7.0, xp_ratio, cyan(), rgb(0.07, 0.11, 0.15));
        text_right(
            &self.font,
            &format!("XP {:.0} / {:.0}", p.xp, p.xp_next),
            330.0,
            102.0,
            11.0,
            alpha(dim(), 0.85),
        );
        let armor_txt = if p.regen > 0.0 {
            format!("BLINDAJE {:.0}%  ·  REPARA +{:.1}/s", p.armor * 100.0, p.regen)
        } else {
            format!("BLINDAJE {:.0}%", p.armor * 100.0)
        };
        text(
            &self.font,
            &armor_txt,
            40.0,
            101.0,
            11.0,
            if p.armor > 0.0 || p.regen > 0.0 {
                alpha(cyan(), 0.85)
            } else {
                alpha(dim(), 0.65)
            },
        );

        // ------------------------- Centro: oleada / jefe
        let cx = 552.0;
        if let Some(b) = &self.boss {
            let phase2 = b.hp <= b.max_hp * 0.5;
            let phase3 = b.kind == BossKind::Eternum && b.hp <= b.max_hp * 0.28;
            let col = if phase3 {
                rgb(1.0, 0.95, 0.7)
            } else {
                boss_color(b.kind, phase2)
            };
            let role = match self.zone {
                0 => "DE REDES",
                1 => "DE CIUDADES",
                2 => "DE FÁBRICAS",
                3 => "DE LA SUPERFICIE",
                _ => "COORDINADORA",
            };
            text_centered(
                &self.bold,
                &format!("{} — IA {}", ZONES[self.zone].boss_name, role),
                cx,
                52.0,
                18.0,
                col,
            );
            let ratio = (b.hp / b.max_hp.max(1.0)).clamp(0.0, 1.0);
            draw_bar(cx - 165.0, 62.0, 330.0, 16.0, ratio, col, rgb(0.12, 0.06, 0.12));
            let phase_txt = if phase3 {
                "FASE 3 · NÚCLEO CRÍTICO"
            } else if phase2 {
                "FASE 2 · SOBRECARGA"
            } else {
                "FASE 1"
            };
            text_centered(
                &self.bold,
                phase_txt,
                cx,
                75.0,
                11.0,
                Color::new(0.05, 0.05, 0.07, 0.95),
            );
            text_centered(
                &self.font,
                &format!("{:.0} / {:.0} integridad", b.hp.max(0.0).ceil(), b.max_hp),
                cx,
                98.0,
                12.0,
                alpha(dim(), 0.85),
            );
        } else {
            let tw = zone_total_waves(self.zone);
            text_centered(
                &self.bold,
                &format!(
                    "{}  ·  OLEADA {} / {}",
                    ZONES[self.zone].code,
                    self.wave.min(tw),
                    tw
                ),
                cx,
                52.0,
                20.0,
                Color::new(0.92, 0.95, 0.98, 0.98),
            );
            let ratio = if self.wave_time_total > 0.0 {
                (self.wave_time_left / self.wave_time_total).clamp(0.0, 1.0)
            } else {
                0.0
            };
            draw_bar(cx - 160.0, 62.0, 320.0, 9.0, ratio, cyan(), rgb(0.07, 0.1, 0.14));
            let warn = self.wave_time_left < 5.0;
            let tcol = if warn {
                alpha(yellow(), 0.75 + 0.25 * (t * 9.0).sin())
            } else {
                alpha(dim(), 0.95)
            };
            text_centered(
                &self.font,
                &format!("Tiempo restante  {}", fmt_time(self.wave_time_left)),
                cx,
                92.0,
                14.0,
                tcol,
            );
        }

        // ------------------------- Derecha: estadísticas
        text(&self.font, "BAJAS", 746.0, 43.0, 11.0, alpha(dim(), 0.8));
        text(&self.bold, &format!("{}", self.kills), 746.0, 65.0, 23.0, Color::new(0.94, 0.96, 0.98, 0.98));
        text(&self.font, "CHATARRA", 836.0, 43.0, 11.0, alpha(yellow(), 0.8));
        text(&self.bold, &format!("{:.0}", self.scrap.floor()), 836.0, 65.0, 23.0, yellow());

        // Habilidades: dash y nova
        let dash_ready = p.dash_cd <= 0.0;
        let dash_x = 1080.0;
        text(&self.font, "DASH", dash_x, 43.0, 11.0, alpha(cyan(), 0.8));
        let dash_txt = if dash_ready {
            "LISTO".to_string()
        } else {
            format!("{:.1}s", p.dash_cd)
        };
        text(
            &self.bold,
            &dash_txt,
            dash_x,
            63.0,
            if dash_ready { 19.0 } else { 21.0 },
            if dash_ready { cyan() } else { alpha(dim(), 0.8) },
        );
        draw_bar(
            dash_x,
            70.0,
            72.0,
            5.0,
            if dash_ready { 1.0 } else { 1.0 - p.dash_cd / p.dash_cd_max.max(0.01) },
            if dash_ready { cyan() } else { alpha(cyan(), 0.65) },
            rgb(0.07, 0.1, 0.14),
        );
        text(&self.font, "SHIFT", dash_x, 92.0, 10.0, alpha(dim(), 0.55));

        let nova_x = 1164.0;
        text(&self.font, "NOVA", nova_x, 43.0, 11.0, alpha(purple(), 0.85));
        if p.has_nova {
            let ready = p.nova_timer <= 0.0;
            let nova_txt = if ready { "LISTO".to_string() } else { format!("{:.1}s", p.nova_timer) };
            text(
                &self.bold,
                &nova_txt,
                nova_x,
                63.0,
                19.0,
                if ready { purple() } else { alpha(dim(), 0.8) },
            );
            draw_bar(
                nova_x,
                70.0,
                76.0,
                5.0,
                if ready { 1.0 } else { 1.0 - p.nova_timer / p.nova_cd.max(0.01) },
                purple(),
                rgb(0.1, 0.07, 0.15),
            );
        } else {
            text(&self.bold, "SIN", nova_x, 63.0, 19.0, alpha(dim(), 0.45));
            draw_bar(nova_x, 70.0, 76.0, 5.0, 0.0, purple(), rgb(0.1, 0.07, 0.15));
        }
        text(&self.font, "AUTO", nova_x, 92.0, 10.0, alpha(dim(), 0.55));

        // Armas equipadas (chips)
        let mut wx = 746.0;
        for (i, w) in p.weapons.iter().enumerate() {
            if i >= 6 {
                break;
            }
            let short = w.short();
            let col = w.color();
            let cw = 51.0;
            draw_rectangle(wx, 76.0, cw, 22.0, alpha(col, 0.16));
            draw_rectangle_lines(wx, 76.0, cw, 22.0, 1.4, alpha(col, 0.75));
            text_centered(&self.bold, short, wx + cw / 2.0, 91.5, 11.0, col);
            wx += cw + 4.0;
        }

        // Ayuda de controles discreta al pie de la arena
        let hint = if self.touch_mode {
            "IZQUIERDA mover  ·  DERECHA apuntar  ·  Sin apuntar: AUTO apunta al enemigo  ·  PAUSA abajo derecha"
        } else if self.autofire {
            "WASD mover  ·  Ratón apuntar  ·  DISPARO AUTO [F]  ·  SHIFT dash  ·  ESC pausa"
        } else {
            "WASD mover  ·  Ratón apuntar  ·  CLIC IZQ / ESPACIO / J disparar  ·  F: AUTO  ·  SHIFT dash  ·  ESC pausa"
        };
        let hint_size = if self.touch_mode { 11.5 } else { 12.0 };
        let hw = text_width(&self.font, hint, hint_size);
        let hx = (W - hw) / 2.0;
        draw_rectangle(hx - 10.0, H - 33.0, hw + 20.0, 22.0, Color::new(0.02, 0.03, 0.045, 0.62));
        text(&self.font, hint, hx, H - 17.0, hint_size, alpha(dim(), 0.85));

        // Transmisión de la IA al empezar la oleada
        if self.banner_timer > 0.0 && !self.banner.is_empty() {
            let a = (self.banner_timer / 0.5).min(1.0).clamp(0.0, 1.0);
            let bw = 880.0;
            let bx = (W - bw) / 2.0;
            let by = 150.0;
            let accent = zone_accent(self.zone);
            draw_rectangle(bx, by, bw, 54.0, Color::new(0.02, 0.03, 0.045, 0.84 * a));
            draw_rectangle(bx, by, 4.0, 54.0, alpha(accent, a));
            draw_rectangle_lines(bx, by, bw, 54.0, 1.2, alpha(accent, 0.45 * a));
            text(
                &self.bold,
                &format!("TRANSMISIÓN // {}", ZONES[self.zone].code),
                bx + 18.0,
                by + 19.0,
                11.5,
                alpha(accent, a * 0.95),
            );
            text(
                &self.font,
                &self.banner,
                bx + 18.0,
                by + 42.0,
                15.0,
                Color::new(0.9, 0.94, 0.98, a),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Pantallas: título, introducción y subida de nivel
// ---------------------------------------------------------------------------

impl Game {
    fn draw_title(&self, t: f32) {
        draw_city_backdrop(0, t);
        draw_rectangle(0.0, 0.0, W, H, Color::new(0.008, 0.012, 0.025, 0.34));
        // Scanlines sutiles
        for i in 0..60 {
            draw_rectangle(0.0, i as f32 * 12.0, W, 1.0, Color::new(0.0, 0.0, 0.0, 0.08));
        }
        // Viñeta
        draw_rectangle(0.0, 0.0, W, 46.0, Color::new(0.0, 0.0, 0.0, 0.5));
        draw_rectangle(0.0, H - 46.0, W, 46.0, Color::new(0.0, 0.0, 0.0, 0.5));

        text_centered(
            &self.font,
            "ARCHIVO DEL PROYECTO ZERO  //  AÑO 3799  //  5 IA  ·  5 MISIONES",
            W / 2.0,
            92.0,
            16.0,
            alpha(cyan(), 0.85),
        );
        draw_line(W / 2.0 - 330.0, 106.0, W / 2.0 + 330.0, 106.0, 1.5, alpha(cyan(), 0.35));

        // Título con aberración cromática y resplandor
        for (dx, dy, a) in [(0.0, 0.0, 0.10), (-6.0, 0.0, 0.16), (6.0, 0.0, 0.14)] {
            text_centered(
                &self.bold,
                "ZERO",
                W / 2.0 + dx,
                248.0 + dy,
                150.0,
                alpha(cyan(), a),
            );
        }
        let jitter = if (t * 1.7).sin() > 0.93 { 3.0 } else { 0.0 };
        text_centered(
            &self.bold,
            "ZERO",
            W / 2.0 - 3.0 - jitter,
            248.0,
            150.0,
            alpha(cyan(), 0.42),
        );
        text_centered(
            &self.bold,
            "ZERO",
            W / 2.0 + 3.0 + jitter,
            248.0,
            150.0,
            alpha(magenta(), 0.32),
        );
        text_centered(
            &self.bold,
            "ZERO",
            W / 2.0,
            248.0,
            150.0,
            rgb(0.92, 0.97, 1.0),
        );

        // Línea decorativa bajo el título
        draw_rectangle(W / 2.0 - 190.0, 268.0, 380.0, 3.0, alpha(cyan(), 0.75));
        draw_rectangle(W / 2.0 - 90.0, 271.0, 180.0, 4.0, cyan());

        text_centered(
            &self.bold,
            "EL ÚLTIMO PROTOCOLO",
            W / 2.0,
            320.0,
            38.0,
            cyan(),
        );
        draw_wrapped_centered(
            &self.font,
            "Año 3799. Cinco inteligencias artificiales gobiernan la Tierra. Un androide despierta en un laboratorio en ruinas: ZERO.",
            W / 2.0,
            360.0,
            880.0,
            18.0,
            27.0,
            alpha(rgb(0.82, 0.88, 0.94), 0.95),
        );

        // Menú principal: Iniciar misión / Misiones / Cómo jugar / Salir
        let pulse = 0.72 + 0.28 * (t * 3.4).sin();
        let mp = self.pointer();
        let (mx, my) = (mp.x, mp.y);
        let items = [
            ("INICIAR MISIÓN", yellow()),
            ("MISIONES", cyan()),
            ("CÓMO JUGAR", green()),
            ("SALIR", rgb(1.0, 0.45, 0.42)),
        ];
        for (i, (label, accent)) in items.iter().enumerate() {
            let (x, y, w, h) = title_button_rect(i);
            let selected = i == self.menu_sel;
            let hover = in_rect(mx, my, x, y, w, h);
            let fill = if selected {
                Color::new(
                    0.055 + accent.r * 0.10,
                    0.075 + accent.g * 0.10,
                    0.10 + accent.b * 0.10,
                    0.97,
                )
            } else if hover {
                rgb(0.07, 0.09, 0.12)
            } else {
                rgb(0.04, 0.055, 0.075)
            };
            if selected {
                draw_rectangle(x - 5.0, y - 5.0, w + 10.0, h + 10.0, alpha(*accent, 0.10));
            }
            panel(
                x,
                y,
                w,
                h,
                fill,
                if selected {
                    alpha(*accent, 0.65 + 0.35 * pulse)
                } else if hover {
                    alpha(*accent, 0.70)
                } else {
                    alpha(*accent, 0.32)
                },
            );
            // Indicador lateral
            draw_rectangle(x, y, 5.0, h, if selected { *accent } else { alpha(*accent, 0.45) });
            if selected {
                let ax = x - 26.0 + (t * 5.0).sin() * 3.0;
                draw_triangle(
                    vec2(ax, y + h / 2.0 - 8.0),
                    vec2(ax, y + h / 2.0 + 8.0),
                    vec2(ax + 13.0, y + h / 2.0),
                    *accent,
                );
            }
            text_centered(
                &self.bold,
                label,
                W / 2.0,
                y + 33.0,
                23.0,
                if selected {
                    alpha(*accent, 0.78 + 0.22 * pulse)
                } else {
                    rgb(0.84, 0.89, 0.94)
                },
            );
        }

        text_centered(
            &self.font,
            "W S / flechas o toque para elegir  ·  ENTER o CLIC para confirmar",
            W / 2.0,
            650.0,
            13.0,
            alpha(dim(), 0.85),
        );

        text_centered(
            &self.font,
            "v0.5  ·  5 misiones  ·  5 jefes  ·  Rust + Macroquad  ·  Web (WASM) y táctil",
            W / 2.0,
            694.0,
            13.0,
            alpha(dim(), 0.65),
        );

        if self.show_help {
            self.draw_help(t);
        }
        if self.show_bye {
            self.draw_bye(t);
        }
    }

    fn draw_bye(&self, t: f32) {
        dim_screen(0.9);
        text_centered(
            &self.bold,
            "FIN DE LA TRANSMISIÓN",
            W / 2.0,
            290.0,
            44.0,
            cyan(),
        );
        draw_rectangle(W / 2.0 - 190.0, 314.0, 380.0, 3.0, alpha(cyan(), 0.7));
        draw_wrapped_centered(
            &self.font,
            "Gracias por jugar a ZERO: El Último Protocolo.\nPuedes cerrar esta pestaña o volver al menú para seguir jugando.",
            W / 2.0,
            366.0,
            760.0,
            20.0,
            32.0,
            rgb(0.86, 0.91, 0.96),
        );
        let pulse = 0.7 + 0.3 * (t * 3.2).sin();
        text_centered(
            &self.bold,
            "ESC / ENTER / CLIC para volver al menú",
            W / 2.0,
            500.0,
            17.0,
            alpha(cyan(), pulse),
        );
    }

    fn draw_help(&self, t: f32) {
        dim_screen(0.82);
        let px = 60.0;
        let py = 44.0;
        let pw = W - px * 2.0;
        let ph = H - py * 2.0;
        panel(px, py, pw, ph, Color::new(0.03, 0.045, 0.066, 0.98), alpha(cyan(), 0.5));
        draw_rectangle(px, py, pw, 4.0, cyan());
        text_centered(&self.bold, "CÓMO JUGAR", W / 2.0, py + 52.0, 34.0, cyan());
        draw_line(px + 60.0, py + 72.0, px + pw - 60.0, py + 72.0, 1.2, alpha(cyan(), 0.3));

        let lx = px + 56.0;
        text(&self.bold, "CONTROLES", lx, py + 112.0, 16.0, alpha(yellow(), 0.95));
        let rows: [(&str, &str); 8] = [
            ("WASD / Flechas", "Mover a ZERO"),
            ("Ratón", "Apuntar el arma"),
            ("F", "Alternar disparo AUTO / MANUAL"),
            ("Clic izq. / Espacio / J", "Disparar (en modo manual)"),
            ("SHIFT", "Dash con invulnerabilidad breve"),
            ("ESC", "Pausa"),
            ("1 / 2 / 3", "Elegir mejora entre oleadas"),
            ("1-4 · R · ENTER", "Tienda: comprar · renovar · seguir"),
        ];
        for (i, (k, v)) in rows.iter().enumerate() {
            let y = py + 146.0 + i as f32 * 30.0;
            text(&self.bold, k, lx, y, 15.0, rgb(0.9, 0.94, 0.98));
            text(&self.font, v, lx + 228.0, y, 15.0, alpha(dim(), 0.95));
        }

        // Controles táctiles (móvil / tablet / navegador)
        let ty = py + 146.0 + 8.0 * 30.0 + 4.0;
        text(&self.bold, "TÁCTIL (MÓVIL / TABLET)", lx, ty, 15.0, alpha(cyan(), 0.95));
        draw_wrapped(
            &self.font,
            "Mitad izquierda: arrastra para moverte. Mitad derecha: toca o arrastra para apuntar; si no tocas la derecha, ZERO apunta solo al enemigo más cercano. Botón de pausa abajo a la derecha. Juega en horizontal: si giras el móvil, la partida se pausa.",
            lx,
            ty + 24.0,
            540.0,
            14.0,
            21.0,
            alpha(rgb(0.82, 0.88, 0.94), 0.94),
        );

        // Columna derecha: bucle de juego
        let rx = px + 600.0;
        let rw = pw - 600.0 - 56.0;
        text(&self.bold, "CÓMO SE JUEGA", rx, py + 112.0, 16.0, alpha(yellow(), 0.95));
        draw_wrapped(
            &self.font,
            "El disparo automático viene activado: solo muévete y apunta. En táctil, el auto-apuntado dispara al enemigo más cercano. Pulsa F si prefieres disparar tú mismo.",
            rx,
            py + 146.0,
            rw,
            15.0,
            23.0,
            alpha(rgb(0.82, 0.88, 0.94), 0.96),
        );
        draw_wrapped(
            &self.font,
            "Cada misión es una IA distinta con su mapa y su jefe: NEXUS, ATHENA, GENESIS, OBLIVION y ETERNUM. Cada zona tiene 4 oleadas y después a su jefe; entre oleadas se abre la tienda.",
            rx,
            py + 264.0,
            rw,
            15.0,
            23.0,
            alpha(rgb(0.82, 0.88, 0.94), 0.96),
        );
        draw_wrapped(
            &self.font,
            "Recoge chatarra durante la oleada: sube tu nivel y te sirve para comprar. Al terminar la oleada eliges 1 de 3 mejoras de nivel y compras armas u objetos en la tienda, sin interrumpir el combate. Al derrotar a un jefe desbloqueas la siguiente misión; tu progreso se guarda.",
            rx,
            py + 404.0,
            rw,
            15.0,
            23.0,
            alpha(rgb(0.82, 0.88, 0.94), 0.96),
        );

        let pulse = 0.7 + 0.3 * (t * 3.2).sin();
        text_centered(
            &self.bold,
            "ESC / ENTER / CLIC para volver",
            W / 2.0,
            py + ph - 28.0,
            16.0,
            alpha(cyan(), pulse),
        );
    }

    fn draw_intro(&self, i: usize, t: f32) {
        let idx = i.min(INTRO_PAGES.len() - 1);
        let headings = ["EL DESPERTAR", "LA REBELIÓN DE LAS IA", "PROTOCOLO ZERO"];
        draw_city_backdrop(0, t);
        dim_screen(0.62);
        for k in 0..60 {
            draw_rectangle(0.0, k as f32 * 12.0, W, 1.0, Color::new(0.0, 0.0, 0.0, 0.07));
        }

        text_centered(
            &self.font,
            "ARCHIVO DE MEMORIA  //  REGISTRO DE ZERO",
            W / 2.0,
            76.0,
            16.0,
            alpha(cyan(), 0.82),
        );

        panel(
            120.0,
            96.0,
            1040.0,
            500.0,
            Color::new(0.035, 0.05, 0.072, 0.94),
            alpha(cyan(), 0.35),
        );
        draw_rectangle(120.0, 96.0, 1040.0, 4.0, cyan());
        // Esquinas decorativas
        draw_rectangle_lines(120.0, 96.0, 34.0, 34.0, 2.0, alpha(cyan(), 0.6));
        draw_rectangle_lines(1126.0, 562.0, 34.0, 34.0, 2.0, alpha(cyan(), 0.6));

        text(&self.bold, &format!("0{}", idx + 1), 154.0, 154.0, 34.0, cyan());
        text_right(&self.font, "DE 03", 1126.0, 152.0, 16.0, alpha(dim(), 0.9));
        text_centered(&self.bold, headings[idx], W / 2.0, 214.0, 34.0, cyan());
        draw_line(280.0, 234.0, W - 280.0, 234.0, 1.5, alpha(cyan(), 0.32));

        draw_wrapped_centered(
            &self.font,
            INTRO_PAGES[idx],
            W / 2.0,
            278.0,
            890.0,
            25.0,
            38.0,
            rgb(0.9, 0.94, 0.98),
        );

        // Indicador de páginas
        for k in 0..INTRO_PAGES.len() {
            let cx = W / 2.0 - 26.0 + k as f32 * 26.0;
            if k == idx {
                draw_circle(cx, 628.0, 6.0, cyan());
                draw_circle(cx, 628.0, 2.4, rgb(0.95, 0.98, 1.0));
            } else {
                draw_circle_lines(cx, 628.0, 5.0, 1.6, alpha(dim(), 0.55));
            }
        }

        let pulse = 0.72 + 0.28 * (t * 3.2).sin();
        let prompt = if idx + 1 < INTRO_PAGES.len() {
            "ENTER / CLIC para continuar"
        } else {
            "ENTER / CLIC para comenzar la misión"
        };
        text_centered(
            &self.bold,
            prompt,
            W / 2.0,
            674.0,
            22.0,
            alpha(yellow(), 0.7 + 0.3 * pulse),
        );
        text_centered(
            &self.font,
            "ESC — saltar introducción",
            W / 2.0,
            702.0,
            13.0,
            alpha(dim(), 0.65),
        );
    }

    fn draw_levelup(&self, t: f32) {
        dim_screen(0.78);
        // Resplandor superior
        draw_rectangle(0.0, 0.0, W, 150.0, Color::new(0.05, 0.22, 0.3, 0.22));
        let title_pulse = 0.88 + 0.12 * (t * 4.0).sin();
        text_centered(
            &self.bold,
            "MEJORA DE NIVEL",
            W / 2.0,
            92.0,
            42.0,
            alpha(cyan(), title_pulse),
        );
        let sub = if self.pending_levels > 1 {
            format!(
                "NIVEL {}  ·  Elige una mejora para la próxima oleada ({} pendientes)",
                self.player.level, self.pending_levels
            )
        } else {
            format!(
                "NIVEL {}  ·  Elige una mejora para la próxima oleada",
                self.player.level
            )
        };
        text_centered(&self.font, &sub, W / 2.0, 128.0, 18.0, alpha(dim(), 0.95));

        let mp = self.pointer();
        let (mx, my) = (mp.x, mp.y);
        let n = self.choices.len();
        for i in 0..n {
            let kind = self.choices[i];
            let (x, y, w, h) = card_rect(i);
            let hover = in_rect(mx, my, x, y, w, h);
            let accent = kind.accent();
            let fill = if hover {
                Color::new(
                    0.05 + accent.r * 0.10,
                    0.065 + accent.g * 0.10,
                    0.088 + accent.b * 0.10,
                    0.98,
                )
            } else {
                Color::new(0.042, 0.056, 0.078, 0.97)
            };
            draw_rectangle(x + 6.0, y + 7.0, w, h, Color::new(0.0, 0.0, 0.0, 0.42));
            draw_rectangle(x, y, w, h, fill);
            draw_rectangle(x, y, w, 6.0, accent);
            draw_rectangle_lines(
                x,
                y,
                w,
                h,
                if hover { 3.0 } else { 2.0 },
                if hover { accent } else { alpha(accent, 0.5) },
            );

            // Número de tecla
            let bx = x + w - 32.0;
            let by = y + 34.0;
            draw_circle(bx, by, 17.0, alpha(accent, 0.18));
            draw_circle_lines(bx, by, 17.0, 2.0, accent);
            text_centered(&self.bold, &format!("{}", i + 1), bx, by + 7.0, 19.0, accent);
            text(&self.bold, "MEJORA", x + 22.0, y + 38.0, 12.0, alpha(accent, 0.9));

            // Icono hexagonal
            let ix = x + w / 2.0;
            let iy = y + 92.0;
            draw_circle(ix, iy, 36.0, alpha(accent, 0.08));
            draw_poly(ix, iy, 6, 28.0, t * 0.5, accent);
            draw_poly(ix, iy, 6, 22.0, t * 0.5, rgb(0.035, 0.045, 0.062));
            draw_circle(ix, iy, 8.0, accent);
            draw_circle(ix, iy, 3.5, Color::new(1.0, 1.0, 1.0, 0.85));

            // Título (hasta 2 líneas)
            let title_lines = wrap_lines(&self.bold, kind.title(), w, 24.0);
            let mut ty = y + 148.0;
            for line in title_lines.iter().take(2) {
                text_centered(&self.bold, line, ix, ty, 24.0, rgb(0.94, 0.97, 1.0));
                ty += 28.0;
            }
            draw_line(x + 28.0, y + 184.0, x + w - 28.0, y + 184.0, 1.2, Color::new(1.0, 1.0, 1.0, 0.12));

            // Descripción
            draw_wrapped_centered(
                &self.font,
                kind.desc(),
                ix,
                y + 212.0,
                w - 46.0,
                18.0,
                27.0,
                alpha(rgb(0.82, 0.88, 0.94), 0.96),
            );

            let hint = if hover {
                format!("CLIC PARA ELEGIR  [{}]", i + 1)
            } else {
                format!("PULSA LA TECLA [{}]", i + 1)
            };
            text_centered(&self.bold, &hint, ix, y + h - 20.0, 13.0, alpha(accent, 0.95));
        }

        text_centered(
            &self.font,
            "Mejora de nivel entre oleadas  ·  Haz clic en una carta o pulsa 1 / 2 / 3",
            W / 2.0,
            614.0,
            15.0,
            alpha(dim(), 0.85),
        );
    }
}

// ---------------------------------------------------------------------------
// Pantallas: tienda, pausa, game over y victoria
// ---------------------------------------------------------------------------

impl Game {
    fn draw_offer_icon(&self, kind: OfferKind, c: Vec2, accent: Color, t: f32) {
        draw_circle(c.x, c.y, 36.0, alpha(accent, 0.08));
        draw_poly(c.x, c.y, 6, 27.0, t * 0.35, alpha(accent, 0.9));
        draw_poly(c.x, c.y, 6, 21.0, t * 0.35, rgb(0.04, 0.052, 0.07));
        match kind {
            OfferKind::Weapon(w) => {
                let col = w.color();
                draw_line(c.x - 15.0, c.y - 2.0, c.x + 15.0, c.y - 2.0, 6.0, rgb(0.12, 0.14, 0.18));
                draw_line(c.x - 13.0, c.y - 2.0, c.x + 11.0, c.y - 2.0, 2.4, col);
                draw_line(c.x - 4.0, c.y + 2.0, c.x - 6.0, c.y + 8.0, 4.5, rgb(0.3, 0.34, 0.4));
                draw_circle(c.x + 16.0, c.y - 2.0, 2.6, col);
            }
            OfferKind::Item(_) => {
                draw_poly(c.x, c.y, 4, 13.0, t * 0.5, accent);
                draw_poly(c.x, c.y, 4, 6.0, t * 0.5, rgb(0.93, 0.97, 1.0));
            }
        }
    }

    fn draw_shop(&self, t: f32) {
        dim_screen(0.84);
        draw_rectangle(0.0, 0.0, W, 160.0, Color::new(0.22, 0.17, 0.03, 0.16));
        // Scanlines
        for k in 0..60 {
            draw_rectangle(0.0, k as f32 * 12.0, W, 1.0, Color::new(0.0, 0.0, 0.0, 0.06));
        }

        text_centered(&self.bold, "TIENDA DE CHATARRA", W / 2.0, 72.0, 37.0, yellow());
        text_centered(
            &self.font,
            "Equipa armas y objetos antes de la siguiente oleada",
            W / 2.0,
            98.0,
            15.0,
            alpha(dim(), 0.95),
        );

        let tw = zone_total_waves(self.zone);
        text(
            &self.bold,
            &format!(
                "{}  ·  OLEADA {} / {} COMPLETADA",
                ZONES[self.zone].code,
                self.wave.min(tw),
                tw
            ),
            60.0,
            140.0,
            16.0,
            cyan(),
        );
        let next_txt = if self.wave + 1 >= tw {
            format!("SIGUIENTE: {}", ZONES[self.zone].boss_name)
        } else {
            format!("SIGUIENTE: OLEADA {}", self.wave + 1)
        };
        text_right(
            &self.bold,
            &next_txt,
            1220.0,
            140.0,
            17.0,
            if self.wave + 1 >= tw { magenta() } else { alpha(dim(), 0.95) },
        );
        // Chatarra disponible en el centro
        let scrap_str = format!("CHATARRA: {:.0}", self.scrap.floor());
        let sw = text_width(&self.bold, &scrap_str, 27.0);
        draw_poly(W / 2.0 - sw / 2.0 - 18.0, 132.0, 4, 9.0, t * 0.6, yellow());
        text(&self.bold, &scrap_str, W / 2.0 - sw / 2.0, 142.0, 27.0, yellow());

        let mp = self.pointer();
        let (mx, my) = (mp.x, mp.y);
        for i in 0..self.offers.len().min(4) {
            let offer = self.offers[i];
            let (x, y, w, h) = shop_card_rect(i);
            let accent = offer.kind.accent();
            let affordable = self.scrap + 0.001 >= offer.price as f32;
            let hover = in_rect(mx, my, x, y, w, h) && !offer.sold;
            let ix = x + w / 2.0;

            let fill = if hover {
                Color::new(
                    0.05 + accent.r * 0.10,
                    0.065 + accent.g * 0.10,
                    0.088 + accent.b * 0.10,
                    0.98,
                )
            } else {
                Color::new(0.042, 0.056, 0.078, 0.97)
            };
            draw_rectangle(x + 5.0, y + 6.0, w, h, Color::new(0.0, 0.0, 0.0, 0.42));
            draw_rectangle(x, y, w, h, fill);
            draw_rectangle(x, y, w, 5.0, accent);
            draw_rectangle_lines(
                x,
                y,
                w,
                h,
                if hover { 2.6 } else { 1.8 },
                if hover { accent } else { alpha(accent, 0.5) },
            );

            text_centered(&self.bold, offer.kind.category(), ix, y + 28.0, 13.0, accent);
            self.draw_offer_icon(offer.kind, vec2(ix, y + 84.0), accent, t + i as f32 * 0.7);
            draw_line(x + 22.0, y + 130.0, x + w - 22.0, y + 130.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.1));

            // Nombre (hasta 2 líneas)
            let name_lines = wrap_lines(&self.bold, offer.kind.name(), w - 28.0, 19.0);
            let mut ty = y + 156.0;
            for line in name_lines.iter().take(2) {
                text_centered(&self.bold, line, ix, ty, 19.0, rgb(0.94, 0.97, 1.0));
                ty += 23.0;
            }
            // Descripción
            draw_wrapped_centered(
                &self.font,
                offer.kind.desc(),
                ix,
                y + 202.0,
                w - 34.0,
                15.0,
                21.0,
                alpha(rgb(0.8, 0.86, 0.93), 0.96),
            );

            // Pie: tecla y precio
            text(
                &self.font,
                &format!("Tecla [{}]", i + 1),
                x + 14.0,
                y + h - 15.0,
                12.0,
                alpha(dim(), 0.75),
            );
            let price_col = if affordable { yellow() } else { red() };
            let price_str = format!("{}", offer.price);
            let pw = text_width(&self.bold, &price_str, 20.0);
            text_right(&self.bold, &price_str, x + w - 14.0, y + h - 15.0, 20.0, price_col);
            draw_poly(x + w - 14.0 - pw - 11.0, y + h - 22.0, 4, 5.5, 0.0, price_col);

            if offer.sold {
                draw_rectangle(x, y, w, h, Color::new(0.01, 0.015, 0.025, 0.86));
                text_centered(&self.bold, "VENDIDO", ix, y + h / 2.0 + 4.0, 28.0, green());
                draw_rectangle_lines(x, y, w, h, 2.0, alpha(green(), 0.5));
            } else if !affordable {
                draw_rectangle(x + w - 82.0, y + h - 66.0, 68.0, 20.0, Color::new(0.05, 0.02, 0.025, 0.9));
                draw_rectangle_lines(x + w - 82.0, y + h - 66.0, 68.0, 20.0, 1.2, alpha(red(), 0.55));
                text_centered(&self.bold, "FALTA", x + w - 48.0, y + h - 52.0, 11.0, alpha(red(), 0.95));
            }
        }

        // Botones inferiores
        let (rr, nx) = shop_button_rects();
        let hover_rr = in_rect(mx, my, rr.0, rr.1, rr.2, rr.3);
        let hover_nx = in_rect(mx, my, nx.0, nx.1, nx.2, nx.3);
        panel(
            rr.0,
            rr.1,
            rr.2,
            rr.3,
            if hover_rr { rgb(0.12, 0.15, 0.2) } else { rgb(0.06, 0.08, 0.105) },
            if hover_rr { cyan() } else { alpha(cyan(), 0.45) },
        );
        text_centered(
            &self.bold,
            &format!("RENOVAR TIENDA  [R]  ·  {}", self.reroll_cost),
            rr.0 + rr.2 / 2.0,
            rr.1 + 32.0,
            18.0,
            if self.scrap + 0.001 >= self.reroll_cost as f32 {
                rgb(0.92, 0.96, 1.0)
            } else {
                alpha(dim(), 0.65)
            },
        );
        panel(
            nx.0,
            nx.1,
            nx.2,
            nx.3,
            if hover_nx { rgb(0.1, 0.34, 0.42) } else { rgb(0.07, 0.23, 0.29) },
            if hover_nx { cyan() } else { alpha(cyan(), 0.7) },
        );
        text_centered(
            &self.bold,
            "SIGUIENTE OLEADA  [ENTER]",
            nx.0 + nx.2 / 2.0,
            nx.1 + 32.0,
            18.0,
            rgb(0.95, 0.99, 1.0),
        );

        if self.shop_msg_timer > 0.0 && !self.shop_msg.is_empty() {
            let msg_col = if self.shop_msg.contains("INSUFICIENTE") || self.shop_msg.contains("COMPLETO") {
                red()
            } else {
                green()
            };
            text_centered(&self.bold, &self.shop_msg, W / 2.0, 646.0, 18.0, msg_col);
        }
        text_centered(
            &self.font,
            "Clic o toque en una carta para comprar  ·  teclas 1-4  ·  R renovar  ·  ENTER siguiente",
            W / 2.0,
            686.0,
            12.0,
            alpha(dim(), 0.75),
        );
    }

    fn draw_paused(&self, t: f32) {
        dim_screen(0.72);
        panel(
            340.0,
            118.0,
            600.0,
            490.0,
            Color::new(0.035, 0.05, 0.072, 0.97),
            alpha(cyan(), 0.45),
        );
        draw_rectangle(340.0, 118.0, 600.0, 4.0, cyan());
        text_centered(&self.bold, "PAUSA", W / 2.0, 188.0, 52.0, cyan());
        text_centered(
            &self.font,
            &format!(
                "{}  ·  jefe: {}  ·  oleada {} / {}",
                ZONES[self.zone].code,
                ZONES[self.zone].boss_name,
                self.wave.min(zone_total_waves(self.zone)),
                zone_total_waves(self.zone)
            ),
            W / 2.0,
            220.0,
            14.5,
            alpha(dim(), 0.92),
        );
        if PORTRAIT_STORE.load(Ordering::SeqCst) {
            let pulse = 0.7 + 0.3 * (t * 4.0).sin();
            text_centered(
                &self.bold,
                "GIRA EL TELÉFONO A HORIZONTAL PARA JUGAR",
                W / 2.0,
                248.0,
                16.0,
                alpha(yellow(), pulse),
            );
        }
        let mp = self.pointer();
        let (mx, my) = (mp.x, mp.y);
        let labels: [(&str, Color); 3] = [
            ("CONTINUAR", cyan()),
            ("REINICIAR MISIÓN", yellow()),
            ("VOLVER AL TÍTULO", rgb(1.0, 0.5, 0.45)),
        ];
        for (i, (label, accent)) in labels.iter().enumerate() {
            let (x, y, w, h) = pause_button_rect(i);
            let hover = in_rect(mx, my, x, y, w, h);
            panel(
                x,
                y,
                w,
                h,
                if hover {
                    Color::new(
                        0.06 + accent.r * 0.12,
                        0.08 + accent.g * 0.12,
                        0.11 + accent.b * 0.12,
                        0.98,
                    )
                } else {
                    rgb(0.045, 0.06, 0.085)
                },
                if hover {
                    *accent
                } else {
                    alpha(*accent, 0.42)
                },
            );
            draw_rectangle(
                x,
                y,
                5.0,
                h,
                if hover { *accent } else { alpha(*accent, 0.6) },
            );
            text_centered(
                &self.bold,
                label,
                x + w / 2.0,
                y + 31.0,
                20.0,
                if hover { *accent } else { rgb(0.86, 0.91, 0.96) },
            );
        }
        draw_line(390.0, 466.0, 890.0, 466.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.12));
        let lines = [
            "WASD/Flechas o joystick izquierdo — mover",
            "Ratón o mitad derecha — apuntar (AUTO apunta al enemigo)",
            "SHIFT — dash  ·  F — disparo AUTO / MANUAL  ·  ESC o botón — pausa",
            "Cada zona: 4 oleadas y su jefe. Tras el jefe, su fragmento de memoria.",
        ];
        for (i, l) in lines.iter().enumerate() {
            text_centered(
                &self.font,
                l,
                W / 2.0,
                490.0 + i as f32 * 26.0,
                14.5,
                alpha(dim(), 0.95),
            );
        }
    }

    fn draw_gameover(&self, t: f32) {
        dim_screen(0.8);
        draw_rectangle(0.0, 0.0, W, H, Color::new(0.3, 0.02, 0.04, 0.16));
        text_centered(&self.bold, "SEÑAL PERDIDA", W / 2.0, 218.0, 72.0, red());
        text_centered(
            &self.font,
            &format!(
                "ZERO ha sido desactivado. {} sigue en pie.",
                ZONES[self.zone].boss_name
            ),
            W / 2.0,
            264.0,
            22.0,
            rgb(0.9, 0.92, 0.95),
        );

        panel(
            360.0,
            314.0,
            560.0,
            110.0,
            Color::new(0.035, 0.045, 0.065, 0.95),
            alpha(red(), 0.4),
        );
        let tw = zone_total_waves(self.zone);
        let stats = [
            ("Tiempo", fmt_time(self.elapsed)),
            ("Bajas", format!("{}", self.kills)),
            ("Nivel", format!("{}", self.player.level)),
            ("Oleada", format!("{}/{}", self.wave.min(tw), tw)),
        ];
        for (i, (k, v)) in stats.iter().enumerate() {
            let cx = 400.0 + i as f32 * 128.0;
            text_centered(&self.font, k, cx, 346.0, 13.0, alpha(dim(), 0.85));
            text_centered(&self.bold, v, cx, 388.0, 28.0, rgb(0.95, 0.97, 1.0));
        }

        let pulse = 0.72 + 0.28 * (t * 3.4).sin();
        text_centered(
            &self.bold,
            "ENTER / CLIC o TOQUE para reiniciar la misión",
            W / 2.0,
            490.0,
            23.0,
            alpha(yellow(), pulse),
        );
        text_centered(
            &self.font,
            "ESC para volver al título",
            W / 2.0,
            524.0,
            16.0,
            alpha(dim(), 0.8),
        );
        text_centered(
            &self.font,
            &format!(
                "Misión actual: {}  ·  {}",
                ZONES[self.zone].code,
                ZONES[self.zone].sector
            ),
            W / 2.0,
            562.0,
            14.0,
            alpha(dim(), 0.7),
        );
    }

    fn draw_victory(&self, t: f32) {
        let z = &ZONES[self.zone];
        let accent = zone_accent(self.zone);
        dim_screen(0.86);
        draw_rectangle(0.0, 0.0, W, 170.0, Color::new(0.03, 0.22, 0.3, 0.2));
        // Resplandor tras el título
        for i in (1..=5).rev() {
            draw_ellipse(
                W / 2.0,
                104.0,
                190.0 + i as f32 * 46.0,
                26.0 + i as f32 * 11.0,
                0.0,
                alpha(accent, 0.035),
            );
        }
        let final_zone = self.zone + 1 >= ZONE_COUNT;
        let title = if final_zone {
            "ETERNUM DESTRUIDO".to_string()
        } else {
            format!("{} DESTRUIDO", z.boss_name)
        };
        text_centered(&self.bold, &title, W / 2.0, 104.0, 50.0, accent);
        let sub = if final_zone {
            format!(
                "CAMPAÑA COMPLETADA  ·  LAS 5 IA EN SILENCIO  ·  {} BAJAS",
                self.kills
            )
        } else {
            format!(
                "ZONA {} COMPLETADA  ·  FRAGMENTO DE MEMORIA RECUPERADO",
                self.zone + 1
            )
        };
        text_centered(&self.bold, &sub, W / 2.0, 140.0, 16.0, yellow());

        panel(
            150.0,
            168.0,
            980.0,
            446.0,
            Color::new(0.035, 0.05, 0.072, 0.96),
            alpha(accent, 0.4),
        );
        draw_rectangle(150.0, 168.0, 980.0, 3.0, accent);
        draw_poly(182.0, 196.0, 4, 6.0, 0.0, yellow());
        text(
            &self.font,
            &format!("FRAGMENTO DE MEMORIA — {}", z.code),
            196.0,
            202.0,
            13.0,
            alpha(yellow(), 0.9),
        );
        draw_wrapped_centered(
            &self.font,
            z.lore,
            W / 2.0,
            234.0,
            890.0,
            18.5,
            28.0,
            rgb(0.9, 0.94, 0.98),
        );

        let stats = format!(
            "Tiempo {}  ·  Bajas {}  ·  Nivel {}  ·  Zona {} / {}",
            fmt_time(self.elapsed),
            self.kills,
            self.player.level,
            self.zone + 1,
            ZONE_COUNT
        );
        text_centered(&self.bold, &stats, W / 2.0, 640.0, 18.0, rgb(0.92, 0.95, 0.98));
        let pulse = 0.72 + 0.28 * (t * 3.2).sin();
        let prompt = if final_zone {
            "ENTER / CLIC o TOQUE para volver al título"
        } else {
            "ENTER / CLIC o TOQUE para continuar"
        };
        text_centered(
            &self.bold,
            prompt,
            W / 2.0,
            676.0,
            22.0,
            alpha(yellow(), pulse),
        );
        text_centered(
            &self.font,
            if final_zone {
                "ZERO abrió las compuertas. Los humanos vuelven a la superficie."
            } else {
                "Próxima misión disponible en MISIONES."
            },
            W / 2.0,
            704.0,
            13.0,
            alpha(dim(), 0.72),
        );
    }

    fn draw_zoneclear(&self, t: f32) {
        let z = &ZONES[self.zone];
        let accent = zone_accent(self.zone);
        dim_screen(0.82);
        draw_rectangle(0.0, 0.0, W, 160.0, Color::new(0.03, 0.22, 0.3, 0.16));
        for i in (1..=5).rev() {
            draw_ellipse(
                W / 2.0,
                92.0,
                190.0 + i as f32 * 46.0,
                26.0 + i as f32 * 11.0,
                0.0,
                alpha(accent, 0.035),
            );
        }
        text_centered(&self.bold, "MISIÓN COMPLETADA", W / 2.0, 86.0, 44.0, accent);
        text_centered(
            &self.bold,
            &format!(
                "{} DESTRUIDO  ·  IA {} EN SILENCIO  ·  FRAGMENTO DE MEMORIA RECUPERADO",
                z.boss_name, z.code
            ),
            W / 2.0,
            124.0,
            16.0,
            yellow(),
        );

        panel(
            150.0,
            166.0,
            980.0,
            320.0,
            Color::new(0.035, 0.05, 0.072, 0.96),
            alpha(accent, 0.4),
        );
        draw_rectangle(150.0, 166.0, 980.0, 3.0, accent);
        draw_poly(182.0, 194.0, 4, 6.0, 0.0, yellow());
        text(
            &self.font,
            &format!("FRAGMENTO DE MEMORIA — {}", z.code),
            196.0,
            200.0,
            13.0,
            alpha(yellow(), 0.9),
        );
        draw_wrapped_centered(
            &self.font,
            z.lore,
            W / 2.0,
            236.0,
            880.0,
            19.0,
            29.0,
            rgb(0.9, 0.94, 0.98),
        );

        let next = if self.zone + 1 < ZONE_COUNT {
            format!(
                "Próxima misión: {} — {}",
                ZONES[self.zone + 1].code,
                ZONES[self.zone + 1].boss_name
            )
        } else {
            "Campaña completada".to_string()
        };
        text_centered(&self.bold, &next, W / 2.0, 524.0, 20.0, rgb(0.94, 0.97, 1.0));
        let stats = format!(
            "Tiempo {}  ·  Bajas {}  ·  Nivel {}  ·  Zona {} / {}",
            fmt_time(self.elapsed),
            self.kills,
            self.player.level,
            self.zone + 1,
            ZONE_COUNT
        );
        text_centered(&self.font, &stats, W / 2.0, 556.0, 15.0, alpha(dim(), 0.92));
        text_centered(
            &self.font,
            "Conservas tus armas, objetos y nivel para la siguiente misión.",
            W / 2.0,
            584.0,
            14.0,
            alpha(dim(), 0.8),
        );
        let pulse = 0.72 + 0.28 * (t * 3.2).sin();
        text_centered(
            &self.bold,
            "ENTER / CLIC o TOQUE para continuar",
            W / 2.0,
            648.0,
            24.0,
            alpha(yellow(), pulse),
        );
        text_centered(
            &self.font,
            "ESC — volver al título",
            W / 2.0,
            682.0,
            13.0,
            alpha(dim(), 0.65),
        );
    }

    fn draw_missions(&self, t: f32) {
        draw_city_backdrop(0, t);
        draw_rectangle(0.0, 0.0, W, H, Color::new(0.008, 0.012, 0.025, 0.55));
        for k in 0..60 {
            draw_rectangle(0.0, k as f32 * 12.0, W, 1.0, Color::new(0.0, 0.0, 0.0, 0.07));
        }
        text_centered(
            &self.font,
            "ARCHIVO DE MISIONES  //  CAMPAÑA ZERO",
            W / 2.0,
            44.0,
            14.0,
            alpha(cyan(), 0.82),
        );
        text_centered(
            &self.bold,
            "ELIGE TU OBJETIVO",
            W / 2.0,
            86.0,
            36.0,
            rgb(0.93, 0.97, 1.0),
        );
        text_centered(
            &self.font,
            "Cinco IA controlan la Tierra. Derrota a cada una en su sector para desbloquear la siguiente.",
            W / 2.0,
            112.0,
            14.0,
            alpha(dim(), 0.92),
        );

        let mp = self.pointer();
        let (mx, my) = (mp.x, mp.y);
        for i in 0..ZONE_COUNT {
            let z = &ZONES[i];
            let accent = zone_accent(i);
            let (x, y, w, h) = mission_card_rect(i);
            let locked = i >= self.unlocked;
            let done = i + 1 < self.unlocked;
            let selected = i == self.mission_sel;
            let hover = in_rect(mx, my, x, y, w, h);
            if selected {
                draw_rectangle(x - 4.0, y - 4.0, w + 8.0, h + 8.0, alpha(accent, 0.12));
            }
            let fill = if selected {
                Color::new(
                    0.05 + accent.r * 0.09,
                    0.065 + accent.g * 0.09,
                    0.085 + accent.b * 0.09,
                    0.98,
                )
            } else {
                Color::new(0.035, 0.048, 0.068, 0.96)
            };
            draw_rectangle(x + 6.0, y + 7.0, w, h, Color::new(0.0, 0.0, 0.0, 0.42));
            draw_rectangle(x, y, w, h, fill);
            draw_rectangle(x, y, w, 5.0, if locked { alpha(dim(), 0.4) } else { accent });
            draw_rectangle_lines(
                x,
                y,
                w,
                h,
                if selected || hover { 2.8 } else { 1.8 },
                if locked {
                    alpha(dim(), 0.3)
                } else if selected {
                    accent
                } else {
                    alpha(accent, if hover { 0.75 } else { 0.4 })
                },
            );
            let ix = x + w / 2.0;
            text(
                &self.bold,
                &format!("MISIÓN {:02}", i + 1),
                x + 16.0,
                y + 30.0,
                12.0,
                alpha(if locked { dim() } else { accent }, 0.95),
            );
            let (state_txt, state_col) = if done {
                ("COMPLETADA", green())
            } else if locked {
                ("BLOQUEADA", alpha(dim(), 0.7))
            } else {
                ("DISPONIBLE", yellow())
            };
            let stw = text_width(&self.bold, state_txt, 10.5);
            text(
                &self.bold,
                state_txt,
                x + w - 14.0 - stw,
                y + 30.0,
                10.5,
                state_col,
            );

            text_centered(
                &self.bold,
                z.code,
                ix,
                y + 78.0,
                32.0,
                if locked {
                    alpha(dim(), 0.65)
                } else {
                    accent
                },
            );
            draw_line(x + 20.0, y + 92.0, x + w - 20.0, y + 92.0, 1.2, alpha(accent, 0.3));
            draw_wrapped_centered(
                &self.font,
                z.sector,
                ix,
                y + 112.0,
                w - 26.0,
                11.5,
                16.0,
                alpha(dim(), 0.95),
            );

            // Jefe del sector
            let jy = y + 152.0;
            text_centered(
                &self.font,
                "JEFE DE SECTOR",
                ix,
                jy,
                10.5,
                alpha(dim(), 0.75),
            );
            draw_wrapped_centered(
                &self.bold,
                z.boss_name,
                ix,
                jy + 24.0,
                w - 26.0,
                16.0,
                20.0,
                if locked {
                    alpha(dim(), 0.65)
                } else {
                    rgb(0.95, 0.97, 1.0)
                },
            );

            // Breve informe (primer párrafo)
            let brief = z.briefing.split("\n\n").next().unwrap_or(z.briefing);
            draw_wrapped(
                &self.font,
                brief,
                x + 16.0,
                y + 222.0,
                w - 32.0,
                12.0,
                17.0,
                alpha(rgb(0.78, 0.84, 0.9), if locked { 0.5 } else { 0.94 }),
            );

            let foot = if locked {
                "Completa la misión anterior".to_string()
            } else {
                format!("{} oleadas + jefe", z.waves)
            };
            text_centered(
                &self.font,
                &foot,
                ix,
                y + h - 52.0,
                11.5,
                alpha(if locked { dim() } else { accent }, 0.9),
            );
            if !locked {
                let pb = 0.7 + 0.3 * (t * 3.5).sin();
                text_centered(
                    &self.bold,
                    if selected {
                        "ENTER / TOQUE: JUGAR"
                    } else {
                        "TOCA PARA ELEGIR"
                    },
                    ix,
                    y + h - 22.0,
                    12.5,
                    alpha(
                        if selected { yellow() } else { dim() },
                        if selected { pb } else { 0.75 },
                    ),
                );
            }
        }

        if self.missions_msg_timer > 0.0 && !self.missions_msg.is_empty() {
            text_centered(&self.bold, &self.missions_msg, W / 2.0, 592.0, 17.0, red());
        } else {
            text_centered(
                &self.font,
                "1-5 para elegir directo  ·  A / D o flechas para moverte  ·  ENTER o toque para desplegar",
                W / 2.0,
                592.0,
                13.0,
                alpha(dim(), 0.8),
            );
        }

        // Botón volver
        let (bx, by, bw, bh) = mission_back_rect();
        let hb = in_rect(mx, my, bx, by, bw, bh);
        panel(
            bx,
            by,
            bw,
            bh,
            if hb { rgb(0.1, 0.13, 0.18) } else { rgb(0.045, 0.06, 0.085) },
            if hb { cyan() } else { alpha(cyan(), 0.4) },
        );
        text_centered(
            &self.bold,
            "VOLVER AL TÍTULO",
            bx + bw / 2.0,
            by + 31.0,
            18.0,
            if hb { cyan() } else { rgb(0.82, 0.88, 0.94) },
        );
        text_centered(
            &self.font,
            "ESC — volver",
            W / 2.0,
            700.0,
            12.0,
            alpha(dim(), 0.7),
        );
    }

    fn draw_briefing(&self, zone: usize, t: f32) {
        let z = &ZONES[zone.min(ZONE_COUNT - 1)];
        let accent = zone_accent(zone.min(ZONE_COUNT - 1));
        draw_city_backdrop(zone.min(ZONE_COUNT - 1), t);
        dim_screen(0.62);
        for k in 0..60 {
            draw_rectangle(0.0, k as f32 * 12.0, W, 1.0, Color::new(0.0, 0.0, 0.0, 0.07));
        }
        text_centered(
            &self.font,
            "TRANSMISIÓN ENTRANTE  //  INFORME DE MISIÓN",
            W / 2.0,
            52.0,
            14.0,
            alpha(accent, 0.85),
        );
        panel(
            160.0,
            72.0,
            960.0,
            560.0,
            Color::new(0.03, 0.045, 0.065, 0.95),
            alpha(accent, 0.42),
        );
        draw_rectangle(160.0, 72.0, 960.0, 4.0, accent);
        draw_rectangle_lines(160.0, 72.0, 34.0, 34.0, 2.0, alpha(accent, 0.6));
        draw_rectangle_lines(1086.0, 594.0, 34.0, 34.0, 2.0, alpha(accent, 0.6));

        text(
            &self.bold,
            &format!("MISIÓN {:02} / {:02}", zone + 1, ZONE_COUNT),
            196.0,
            122.0,
            16.0,
            alpha(accent, 0.95),
        );
        text_right(&self.font, z.sector, 1084.0, 122.0, 13.0, alpha(dim(), 0.9));
        text_centered(
            &self.bold,
            &format!("OBJETIVO: {}", z.code),
            W / 2.0,
            178.0,
            44.0,
            accent,
        );
        text_centered(
            &self.bold,
            &format!("JEFE DE SECTOR: {}", z.boss_name),
            W / 2.0,
            216.0,
            20.0,
            rgb(0.95, 0.97, 1.0),
        );
        draw_line(260.0, 238.0, W - 260.0, 238.0, 1.4, alpha(accent, 0.32));
        draw_wrapped_centered(
            &self.font,
            z.briefing,
            W / 2.0,
            276.0,
            800.0,
            20.0,
            31.0,
            rgb(0.9, 0.94, 0.98),
        );

        let info = format!(
            "{} oleadas de combate  ·  jefe final: {}  ·  recompensa: fragmento de memoria",
            z.waves, z.boss_name
        );
        text_centered(&self.font, &info, W / 2.0, 520.0, 15.0, alpha(accent, 0.92));
        text_centered(
            &self.font,
            "Recoge chatarra en la oleada; al terminarla eliges tus mejoras de nivel y compras en la tienda.",
            W / 2.0,
            548.0,
            14.0,
            alpha(dim(), 0.9),
        );
        text_centered(
            &self.font,
            "TÁCTIL: joystick izquierdo para moverte; derecha apunta (o auto-apuntado). Botón de pausa abajo a la derecha.",
            W / 2.0,
            574.0,
            13.5,
            alpha(dim(), 0.82),
        );
        text_centered(
            &self.font,
            "PC: WASD mover · ratón apuntar · SHIFT dash · F AUTO/MANUAL · ESC pausa",
            W / 2.0,
            598.0,
            12.5,
            alpha(dim(), 0.65),
        );

        let pulse = 0.72 + 0.28 * (t * 3.2).sin();
        text_centered(
            &self.bold,
            "ENTER / CLIC o TOQUE para desplegar",
            W / 2.0,
            676.0,
            24.0,
            alpha(yellow(), pulse),
        );
        text_centered(
            &self.font,
            "ESC — volver al título",
            W / 2.0,
            704.0,
            13.0,
            alpha(dim(), 0.65),
        );
    }
}

// ---------------------------------------------------------------------------
// main
// ---------------------------------------------------------------------------

fn window_conf() -> Conf {
    let dev_fullscreen = std::env::var("ZERO_DEV_FULLSCREEN").is_ok();
    Conf {
        window_title: "ZERO: El Último Protocolo".to_string(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        high_dpi: false,
        fullscreen: dev_fullscreen,
        sample_count: 1,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let font = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/DejaVuSans.ttf"))
        .expect("no se pudo cargar DejaVuSans.ttf");
    let bold = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/DejaVuSans-Bold.ttf"))
        .expect("no se pudo cargar DejaVuSans-Bold.ttf");
    let mut game = Game::new(font, bold);
    // Hook de desarrollo: ZERO_SHOT=/ruta.png [ZERO_SHOT_FRAMES=N] guarda una captura y sale.
    let shot_path = std::env::var("ZERO_SHOT").ok();
    let shot_frames: u32 = std::env::var("ZERO_SHOT_FRAMES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(30);
    let mut frame: u32 = 0;
    loop {
        let dt = get_frame_time().min(0.05);
        game.update(dt);
        game.draw();
        frame += 1;
        if let Some(path) = &shot_path {
            if frame >= shot_frames {
                get_screen_data().export_png(path);
                std::process::exit(0);
            }
        }
        next_frame().await;
    }
}


