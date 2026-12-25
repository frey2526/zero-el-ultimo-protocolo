use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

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

const TOTAL_WAVES: u32 = 4;
const WAVE_DURATIONS: [f32; 3] = [20.0, 25.0, 30.0];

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

const VICTORY_LORE: &str = "«ETERNUM coordina a las cuatro IA restantes desde el núcleo. ATHENA protege las ciudades. GENESIS controla las fábricas. OBLIVION purga lo que queda de la superficie. Los humanos siguen ocultos bajo tierra.»\n\n— Registro de archivo de NEXUS";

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
    let h = 50.0;
    let x = (W - w) / 2.0;
    let y = 418.0 + i as f32 * 62.0;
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
    Intro(usize),
    Playing,
    Paused,
    LevelUp,
    Shop,
    GameOver,
    Victory,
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
            WeaponKind::PulseRifle => 14,
            WeaponKind::Smg => 18,
            WeaponKind::Shotgun => 24,
            WeaponKind::Railgun => 32,
            WeaponKind::Minigun => 30,
            WeaponKind::Flamethrower => 26,
            WeaponKind::ArcCaster => 34,
            WeaponKind::PlasmaCannon => 38,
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
            ShopItem::Servo => 16,
            ShopItem::Armor => 14,
            ShopItem::Motor => 12,
            ShopItem::Magnet => 10,
            ShopItem::Condenser => 16,
            ShopItem::CritCore => 18,
            ShopItem::Drone => 26,
            ShopItem::Nova => 24,
            ShopItem::Stabilizer => 10,
            ShopItem::Piercing => 18,
            ShopItem::HeavyArmor => 28,
            ShopItem::ShieldCore => 26,
            ShopItem::NanoRepair => 24,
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
    shoot_timer: f32,
    hit_flash: f32,
    wobble: f32,
}

struct Boss {
    pos: Vec2,
    hp: f32,
    max_hp: f32,
    radius: f32,
    ring_timer: f32,
    summon_timer: f32,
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
    Xp(f32),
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
    touch_move_id: Option<u64>,
    touch_move_origin: Vec2,
    touch_move_vec: Vec2,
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
            wave: 1,
            wave_time_left: 0.0,
            wave_time_total: 0.0,
            scrap: 0.0,
            offers: Vec::new(),
            reroll_cost: 2,
            shop_msg: String::new(),
            shop_msg_timer: 0.0,
            cursor_hidden: false,
            autofire: true,
            menu_sel: 0,
            show_help: false,
            show_bye: false,
            touch_pointer: None,
            touch_aim: None,
            touch_move_id: None,
            touch_move_origin: Vec2::ZERO,
            touch_move_vec: Vec2::ZERO,
            dev_auto: std::env::var("ZERO_DEV_AUTO").is_ok(),
            auto_wait: 0.0,
        };
        // Hook de desarrollo: ZERO_DEV_SCREEN=intro|playing|boss|levelup|shop|victory|gameover
        if let Ok(dev) = std::env::var("ZERO_DEV_SCREEN") {
            match dev.as_str() {
                "intro" => game.screen = Screen::Intro(0),
                "help" => {
                    game.screen = Screen::Title;
                    game.show_help = true;
                }
                "playing" => game.start_run(),
                "arsenal" => {
                    game.start_run();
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
                    game.start_run();
                    game.pending_shop = false;
                    game.elapsed = 60.0;
                    game.wave = TOTAL_WAVES;
                    game.wave_time_total = 0.0;
                    game.wave_time_left = 0.0;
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
                    game.spawn_boss();
                }
                "levelup" => {
                    game.start_run();
                    game.wave_time_left = 999.0;
                    game.wave_time_total = 999.0;
                    game.player.level = 3;
                    game.pending_levels = 1;
                    let choices = game.roll_choices();
                    game.choices = choices;
                    game.screen = Screen::LevelUp;
                }
                "shop" => {
                    game.start_run();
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
                "victory" => {
                    game.start_run();
                    game.elapsed = 97.0;
                    game.kills = 214;
                    game.player.level = 8;
                    game.wave = TOTAL_WAVES;
                    game.boss = None;
                    game.screen = Screen::Victory;
                }
                "gameover" => {
                    game.start_run();
                    game.elapsed = 47.0;
                    game.kills = 64;
                    game.player.level = 4;
                    game.player.hp = 0.0;
                    game.screen = Screen::GameOver;
                }
                _ => {}
            }
        }
        game
    }

    fn start_run(&mut self) {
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
        self.reroll_cost = 2;
        self.shop_msg.clear();
        self.shop_msg_timer = 0.0;
        self.start_wave(1);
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
        if w >= TOTAL_WAVES {
            self.wave_time_total = 0.0;
            self.wave_time_left = 0.0;
            self.spawn_boss();
        } else {
            let dur = WAVE_DURATIONS[((w - 1) as usize).min(WAVE_DURATIONS.len() - 1)];
            self.wave_time_total = dur;
            self.wave_time_left = dur;
        }
        self.screen = Screen::Playing;
    }

    fn spawn_boss(&mut self) {
        self.boss = Some(Boss {
            pos: vec2(W / 2.0, PLAY_Y0 + 80.0),
            hp: 720.0,
            max_hp: 720.0,
            radius: 46.0,
            ring_timer: 2.0,
            summon_timer: 4.0,
            hit_flash: 0.0,
            rotation: 0.0,
        });
        self.shake = 0.55;
    }

    fn finish_wave(&mut self) {
        let collected: Vec<Pickup> = self.pickups.drain(..).collect();
        let mut xp_gain = 0.0f32;
        for pk in collected {
            match pk.kind {
                PickupKind::Xp(v) => {
                    self.scrap += v;
                    xp_gain += v;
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
        self.reroll_cost = 2;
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
        self.reroll_cost += 1;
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
    /// y punto de apuntado (mitad derecha).
    fn poll_touch(&mut self) {
        let list = touches();
        let mut latest: Option<Vec2> = None;
        let mut right: Option<Vec2> = None;
        let mut left_start: Option<(u64, Vec2)> = None;
        let mut move_pos: Option<Vec2> = None;
        for t in &list {
            let active = matches!(
                t.phase,
                TouchPhase::Started | TouchPhase::Moved | TouchPhase::Stationary
            );
            if !active {
                continue;
            }
            let p = to_virtual(t.position.x, t.position.y);
            latest = Some(p);
            if p.x >= W * 0.5 {
                right = Some(p);
            } else if t.phase == TouchPhase::Started && left_start.is_none() {
                left_start = Some((t.id, p));
            }
            if Some(t.id) == self.touch_move_id {
                move_pos = Some(p);
            }
        }
        self.touch_pointer = latest;
        self.touch_aim = right;
        if let Some(p) = move_pos {
            let d = p - self.touch_move_origin;
            let len = d.length();
            let max_r = 62.0;
            let v = if len > max_r { d * (max_r / len) } else { d };
            self.touch_move_vec = v / max_r;
        } else if self.touch_move_id.is_some() && left_start.is_none() {
            // El dedo del joystick se levantó
            self.touch_move_id = None;
            self.touch_move_vec = Vec2::ZERO;
        }
        if self.touch_move_id.is_none() {
            if let Some((id, p)) = left_start {
                // Solo lo tratamos como joystick si no es un toque de menú
                if self.screen == Screen::Playing {
                    self.touch_move_id = Some(id);
                    self.touch_move_origin = p;
                    self.touch_move_vec = Vec2::ZERO;
                }
            }
        }
    }

    fn update(&mut self, dt: f32) {
        self.poll_touch();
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
                    if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
                        self.menu_sel = (self.menu_sel + 2) % 3;
                    }
                    if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
                        self.menu_sel = (self.menu_sel + 1) % 3;
                    }
                    let mp = self.pointer();
                    let mut clicked: Option<usize> = None;
                    for i in 0..3 {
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
                            0 => self.screen = Screen::Intro(0),
                            1 => self.show_help = true,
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
            Screen::Intro(i) => {
                if is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                    || tap_pressed()
                {
                    if i + 1 < INTRO_PAGES.len() {
                        self.screen = Screen::Intro(i + 1);
                    } else {
                        self.start_run();
                    }
                } else if is_key_pressed(KeyCode::Escape) {
                    self.start_run();
                }
            }
            Screen::Playing => {
                if is_key_pressed(KeyCode::Escape) {
                    self.screen = Screen::Paused;
                } else {
                    self.update_playing(dt);
                }
            }
            Screen::Paused => {
                if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Enter) {
                    self.screen = Screen::Playing;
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
            Screen::GameOver => {
                if is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                    || tap_pressed()
                {
                    self.start_run();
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
        let roll = randf(0.0, 1.0);
        let kind = if roll < 0.22 && (self.wave >= 2 || progress > 0.35) {
            EnemyKind::Shooter
        } else if roll < 0.46 && (self.wave >= 2 || progress > 0.15) {
            EnemyKind::Sentinel
        } else {
            EnemyKind::Drone
        };
        let edge = randi(4);
        let pos = match edge {
            0 => vec2(randf(PLAY_X0, PLAY_X1), PLAY_Y0 - 26.0),
            1 => vec2(randf(PLAY_X0, PLAY_X1), PLAY_Y1 + 26.0),
            2 => vec2(PLAY_X0 - 26.0, randf(PLAY_Y0, PLAY_Y1)),
            _ => vec2(PLAY_X1 + 26.0, randf(PLAY_Y0, PLAY_Y1)),
        };
        let hp_mult = 1.0 + progress * 0.9;
        let (hp, speed, radius, damage, xp, shoot_timer) = match kind {
            EnemyKind::Drone => (
                16.0 * hp_mult,
                randf(92.0, 118.0) * (1.0 + progress * 0.12),
                12.0,
                8.0,
                3,
                0.0,
            ),
            EnemyKind::Sentinel => (
                54.0 * hp_mult,
                52.0 * (1.0 + progress * 0.1),
                18.0,
                15.0,
                6,
                0.0,
            ),
            EnemyKind::Shooter => (28.0 * hp_mult, 66.0, 14.0, 9.0, 5, randf(1.4, 2.4)),
        };
        self.enemies.push(Enemy {
            id: self.next_id,
            kind,
            pos,
            hp,
            max_hp: hp,
            radius,
            speed,
            damage,
            xp,
            shoot_timer,
            hit_flash: 0.0,
            wobble: randf(0.0, TAU),
        });
        self.next_id += 1;
    }

    fn update_playing(&mut self, dt: f32) {
        self.elapsed += dt;
        self.shake = (self.shake - dt * 2.1).max(0.0);

        // Temporizador de oleada (la oleada final es el jefe)
        if self.wave < TOTAL_WAVES {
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

        // Apuntado: ratón, o táctil (mitad derecha apunta; si solo usas el
        // joystick izquierdo, ZERO dispara hacia donde se mueve)
        if let Some(p) = self.touch_aim {
            let v = p - self.player.pos;
            if v.length_squared() > 16.0 {
                self.player.facing = v.normalize();
            }
        } else if self.touch_move_id.is_some() {
            let v = self.touch_move_vec;
            if v.length_squared() > 0.03 {
                self.player.facing = v.normalize();
            }
        } else {
            let v = mouse_virtual() - self.player.pos;
            if v.length_squared() > 16.0 {
                self.player.facing = v.normalize();
            }
        }
        // Modo de desarrollo: apuntar al enemigo o jefe más cercano
        if self.dev_auto {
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
        if self.wave >= TOTAL_WAVES {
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
                let progress =
                    ((self.wave.saturating_sub(1)) as f32 + wave_progress) / TOTAL_WAVES as f32;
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

        // Jefe
        if self.boss.is_some() {
            let ppos = self.player.pos;
            let player_radius = self.player.radius;
            let mut ring_bullets: Vec<Bullet> = Vec::new();
            let mut add_enemies: Vec<Enemy> = Vec::new();
            let mut contact = 0.0f32;
            if let Some(b) = self.boss.as_mut() {
                b.hit_flash = (b.hit_flash - dt * 3.5).max(0.0);
                let phase2 = b.hp <= b.max_hp * 0.5;
                b.rotation += dt * if phase2 { 2.2 } else { 1.2 };
                let speed = if phase2 { 82.0 } else { 50.0 };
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

                b.ring_timer -= dt;
                if b.ring_timer <= 0.0 {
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

                b.summon_timer -= dt;
                if b.summon_timer <= 0.0 {
                    b.summon_timer = if phase2 { 5.2 } else { 7.5 };
                    for _ in 0..3 {
                        let ang = randf(0.0, TAU);
                        let pos = b.pos + vec2(ang.cos(), ang.sin()) * (b.radius + 26.0);
                        let pos = vec2(
                            pos.x.clamp(PLAY_X0 + 20.0, PLAY_X1 - 20.0),
                            pos.y.clamp(PLAY_Y0 + 20.0, PLAY_Y1 - 20.0),
                        );
                        add_enemies.push(Enemy {
                            id: self.next_id,
                            kind: EnemyKind::Drone,
                            pos,
                            hp: 18.0,
                            max_hp: 18.0,
                            radius: 11.0,
                            speed: 120.0,
                            damage: 8.0,
                            xp: 3,
                            shoot_timer: 0.0,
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
                };
                for _ in 0..10 {
                    let ang = randf(0.0, TAU);
                    let sp = randf(40.0, 210.0);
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
                let missing = 1.0 - (self.player.hp / self.player.max_hp.max(1.0)).clamp(0.0, 1.0);
                let drop = if randf(0.0, 1.0) < 0.055 + missing * 0.09 {
                    PickupKind::Med(18.0)
                } else {
                    PickupKind::Xp(e.xp as f32)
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
            self.screen = Screen::Victory;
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
                PickupKind::Xp(v) => {
                    self.scrap += v;
                    self.add_xp(v);
                }
                PickupKind::Med(v) => {
                    self.player.hp = (self.player.hp + v).min(self.player.max_hp);
                }
            }
        }
        // Si se subió de nivel recogiendo, abrir la pantalla de mejora
        if self.pending_levels > 0 && self.screen == Screen::Playing {
            let choices = self.roll_choices();
            self.choices = choices;
            self.screen = Screen::LevelUp;
            return;
        }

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
            Screen::Intro(i) => self.draw_intro(i, t),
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

fn draw_city_backdrop(t: f32) {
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

fn draw_arena_bg(off: Vec2) {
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
    for d in &g.decals {
        let p = d.pos + off;
        if p.x < PLAY_X0 || p.x > PLAY_X1 || p.y < PLAY_Y0 || p.y > PLAY_Y1 {
            continue;
        }
        match d.kind {
            0 => {
                // Pequeños tornillos y escombros metálicos
                let c = rgb(0.34, 0.37, 0.42);
                orect(p, d.size * 1.6, d.size * 0.7, d.rot, c);
                orect(p + vec2(4.0, 2.5), d.size, d.size * 0.55, d.rot + 0.7, rgb(0.27, 0.29, 0.33));
                draw_circle(p.x - 3.0, p.y - 1.0, d.size * 0.22, rgb(0.5, 0.53, 0.58));
            }
            1 => {
                // Manchas de aceite / charcos
                draw_ellipse(p.x, p.y, d.size * 1.9, d.size * 1.15, d.rot, Color::new(0.015, 0.02, 0.025, 0.27));
                draw_ellipse(
                    p.x - 3.0,
                    p.y - 2.0,
                    d.size * 1.2,
                    d.size * 0.55,
                    d.rot - 0.3,
                    Color::new(0.28, 0.36, 0.45, 0.10),
                );
            }
            _ => {
                // Bloques de hormigón / escombros
                draw_ellipse(p.x + 5.0, p.y + 8.0, d.size * 1.25, d.size * 0.7, d.rot, Color::new(0.0, 0.0, 0.0, 0.3));
                orect(p, d.size * 1.45, d.size * 0.82, d.rot, rgb(0.3, 0.31, 0.33));
                orect(
                    p + vec2(6.0, -5.0),
                    d.size * 0.9,
                    d.size * 0.55,
                    d.rot - 0.45,
                    rgb(0.37, 0.38, 0.4),
                );
                orect(
                    p + vec2(-7.0, 5.0),
                    d.size * 0.62,
                    d.size * 0.42,
                    d.rot + 0.5,
                    rgb(0.24, 0.25, 0.27),
                );
                // Varilla de acero oxidada
                let a = p + vec2(-d.size * 0.45, -d.size * 0.2);
                let b = p + vec2(d.size * 0.38, d.size * 0.25);
                draw_line(a.x, a.y, b.x, b.y, 2.0, rgb(0.42, 0.22, 0.14));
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

fn draw_boss(b: &Boss, off: Vec2, player_pos: Vec2, t: f32) {
    let pos = b.pos + off;
    let phase2 = b.hp <= b.max_hp * 0.5;
    let main = if phase2 { orange() } else { magenta() };
    let sec = if phase2 { red() } else { cyan() };
    let r = b.radius;

    // Aura
    for i in (1..=4).rev() {
        let rr = r + 18.0 + i as f32 * 16.0 + (t * 3.0).sin() * 3.0;
        draw_circle(pos.x, pos.y, rr, alpha(main, 0.028));
    }
    // Sombra
    draw_ellipse(pos.x + 5.0, pos.y + 13.0, r * 1.15, r * 0.7, 0.0, Color::new(0.0, 0.0, 0.0, 0.4));

    // Anillo exterior giratorio con 8 segmentos
    let rot = b.rotation;
    for i in 0..8 {
        let a = rot + i as f32 * TAU / 8.0;
        let p = pos + vec2(a.cos(), a.sin()) * (r + 10.0);
        orect(p, 16.0, 9.0, a + PI * 0.5, rgb(0.2, 0.22, 0.28));
        orect(p, 10.0, 4.0, a + PI * 0.5, alpha(sec, 0.9));
    }
    // Cuerpo principal hexagonal
    draw_poly(pos.x, pos.y, 6, r * 1.12, -rot * 0.6, rgb(0.09, 0.1, 0.13));
    draw_poly(pos.x, pos.y, 6, r * 0.98, -rot * 0.6, rgb(0.24, 0.27, 0.33));
    draw_poly(pos.x, pos.y, 6, r * 0.8, -rot * 0.6 + PI / 6.0, rgb(0.36, 0.41, 0.48));
    draw_poly(pos.x, pos.y, 6, r * 0.62, -rot * 0.6, rgb(0.12, 0.14, 0.18));
    // Aristas
    for i in 0..6 {
        let a = -rot * 0.6 + i as f32 * TAU / 6.0;
        let p1 = pos + vec2(a.cos(), a.sin()) * r * 0.64;
        let p2 = pos + vec2(a.cos(), a.sin()) * r * 0.97;
        draw_line(p1.x, p1.y, p2.x, p2.y, 2.2, alpha(sec, 0.45));
    }
    // Ojo central que mira al jugador
    let to_p = (player_pos + off) - pos;
    let eye_dir = if to_p.length_squared() > 1.0 {
        to_p.normalize()
    } else {
        vec2(1.0, 0.0)
    };
    draw_circle(pos.x, pos.y, r * 0.5, alpha(main, 0.3));
    draw_circle(pos.x, pos.y, r * 0.38, main);
    let pupil = pos + eye_dir * r * 0.14;
    draw_circle(pupil.x, pupil.y, r * 0.2, rgb(0.05, 0.06, 0.1));
    draw_circle(pupil.x, pupil.y, r * 0.09, Color::new(1.0, 1.0, 1.0, 0.95));
    // Pupila blanca mirando al jugador
    let glint = pos + eye_dir * r * 0.18 + vec2(-3.0, -3.0);
    draw_circle(glint.x, glint.y, 2.4, Color::new(1.0, 1.0, 1.0, 0.8));

    // Núcleos flotantes
    for i in 0..3 {
        let a = -rot * 1.7 + i as f32 * TAU / 3.0;
        let p = pos + vec2(a.cos(), a.sin()) * (r * 0.78);
        draw_circle(p.x, p.y, 5.0, alpha(sec, 0.85));
        draw_circle(p.x, p.y, 2.2, Color::new(1.0, 1.0, 1.0, 0.9));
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
            PickupKind::Xp(v) => {
                let r = (5.0 + (v * 0.42).min(4.0)).max(5.0);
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
        draw_city_backdrop(t);
        draw_arena_bg(off);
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
            let col = if phase2 { orange() } else { magenta() };
            text_centered(&self.bold, "NEXUS — IA DE REDES", cx, 52.0, 20.0, col);
            let ratio = (b.hp / b.max_hp.max(1.0)).clamp(0.0, 1.0);
            draw_bar(cx - 165.0, 62.0, 330.0, 16.0, ratio, col, rgb(0.12, 0.06, 0.12));
            text_centered(
                &self.bold,
                &if phase2 { "FASE 2 · SOBRECARGA".to_string() } else { "FASE 1".to_string() },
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
            text_centered(
                &self.bold,
                &format!("OLEADA {} / {}", self.wave.min(TOTAL_WAVES), TOTAL_WAVES),
                cx,
                52.0,
                21.0,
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
        let hint = if self.autofire {
            "WASD mover  ·  Ratón apuntar  ·  DISPARO AUTO [F]  ·  SHIFT dash  ·  ESC pausa"
        } else {
            "WASD mover  ·  Ratón apuntar  ·  CLIC IZQ / ESPACIO / J disparar  ·  F: AUTO  ·  SHIFT dash  ·  ESC pausa"
        };
        let hw = text_width(&self.font, hint, 12.0);
        let hx = (W - hw) / 2.0;
        draw_rectangle(hx - 10.0, H - 33.0, hw + 20.0, 22.0, Color::new(0.02, 0.03, 0.045, 0.62));
        text(&self.font, hint, hx, H - 17.0, 12.0, alpha(dim(), 0.85));
    }
}

// ---------------------------------------------------------------------------
// Pantallas: título, introducción y subida de nivel
// ---------------------------------------------------------------------------

impl Game {
    fn draw_title(&self, t: f32) {
        draw_city_backdrop(t);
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
            "ARCHIVO DEL PROYECTO ZERO  //  AÑO 3799  //  SECTOR 01: NEXUS",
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

        // Menú principal: Iniciar misión / Cómo jugar / Salir
        let pulse = 0.72 + 0.28 * (t * 3.4).sin();
        let mp = self.pointer();
        let (mx, my) = (mp.x, mp.y);
        let items = [
            ("INICIAR MISIÓN", yellow()),
            ("CÓMO JUGAR", cyan()),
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
            626.0,
            13.0,
            alpha(dim(), 0.85),
        );

        text_centered(
            &self.font,
            "v0.4  ·  Zona 1 de 5  ·  Rust + Macroquad  ·  Web (WASM) y táctil",
            W / 2.0,
            688.0,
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
            ("1 / 2 / 3", "Elegir mejora al subir de nivel"),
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
            "Mitad izquierda: arrastra para moverte. Mitad derecha: toca o arrastra para apuntar. Con el disparo AUTO activado, ZERO ataca solo.",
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
            "El disparo automático viene activado: solo muévete y apunta con el ratón. Pulsa F si prefieres disparar tú mismo.",
            rx,
            py + 146.0,
            rw,
            15.0,
            23.0,
            alpha(rgb(0.82, 0.88, 0.94), 0.96),
        );
        draw_wrapped(
            &self.font,
            "Cada oleada dura 20-30 s. Los enemigos sueltan chatarra: recógela para subir de nivel y elegir 1 de 3 mejoras. Al terminar la oleada se abre la tienda para comprar armas y objetos.",
            rx,
            py + 264.0,
            rw,
            15.0,
            23.0,
            alpha(rgb(0.82, 0.88, 0.94), 0.96),
        );
        draw_wrapped(
            &self.font,
            "La 4.ª oleada es el jefe NEXUS: dos fases, anillos de balas, drones y un núcleo que te persigue. Destrúyelo para liberar la Zona 1.",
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
        draw_city_backdrop(t);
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
            "MEJORA DE SISTEMA",
            W / 2.0,
            92.0,
            42.0,
            alpha(cyan(), title_pulse),
        );
        let sub = if self.pending_levels > 1 {
            format!(
                "NIVEL {}  ·  Elige una mejora ({} pendientes)",
                self.player.level, self.pending_levels
            )
        } else {
            format!("NIVEL {}  ·  Elige una mejora", self.player.level)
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
            "Haz clic en una carta o pulsa 1 / 2 / 3",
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

        text(
            &self.bold,
            &format!("OLEADA {} COMPLETADA", self.wave.min(TOTAL_WAVES)),
            60.0,
            140.0,
            17.0,
            cyan(),
        );
        let next_txt = if self.wave + 1 >= TOTAL_WAVES {
            "SIGUIENTE: JEFE NEXUS".to_string()
        } else {
            format!("SIGUIENTE: OLEADA {}", self.wave + 1)
        };
        text_right(
            &self.bold,
            &next_txt,
            1220.0,
            140.0,
            17.0,
            if self.wave + 1 >= TOTAL_WAVES { magenta() } else { alpha(dim(), 0.95) },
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
            "Clic o teclas 1-4 para comprar  ·  R para renovar  ·  ENTER para continuar",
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
            170.0,
            600.0,
            370.0,
            Color::new(0.035, 0.05, 0.072, 0.96),
            alpha(cyan(), 0.45),
        );
        draw_rectangle(340.0, 170.0, 600.0, 4.0, cyan());
        text_centered(&self.bold, "PAUSA", W / 2.0, 250.0, 64.0, cyan());
        let pulse = 0.75 + 0.25 * (t * 3.0).sin();
        text_centered(
            &self.bold,
            "ENTER / ESC para reanudar",
            W / 2.0,
            300.0,
            22.0,
            alpha(yellow(), pulse),
        );
        draw_line(390.0, 326.0, 890.0, 326.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.12));
        let lines = [
            "WASD / Flechas — mover",
            "Ratón — apuntar   ·   Clic izq. / Espacio / J — disparar",
            "SHIFT — dash   ·   La Onda Nova es automática",
            "Cada oleada termina en la tienda; tras la 3ª llega NEXUS.",
        ];
        for (i, l) in lines.iter().enumerate() {
            text_centered(&self.font, l, W / 2.0, 366.0 + i as f32 * 34.0, 17.0, alpha(dim(), 0.95));
        }
    }

    fn draw_gameover(&self, t: f32) {
        dim_screen(0.8);
        draw_rectangle(0.0, 0.0, W, H, Color::new(0.3, 0.02, 0.04, 0.16));
        text_centered(&self.bold, "SEÑAL PERDIDA", W / 2.0, 218.0, 72.0, red());
        text_centered(
            &self.font,
            "ZERO ha sido desactivado. La red de NEXUS sigue en pie.",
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
        let stats = [
            ("Tiempo", fmt_time(self.elapsed)),
            ("Bajas", format!("{}", self.kills)),
            ("Nivel", format!("{}", self.player.level)),
            ("Oleada", format!("{}/{}", self.wave.min(TOTAL_WAVES), TOTAL_WAVES)),
        ];
        for (i, (k, v)) in stats.iter().enumerate() {
            let cx = 400.0 + i as f32 * 128.0;
            text_centered(&self.font, k, cx, 346.0, 13.0, alpha(dim(), 0.85));
            text_centered(&self.bold, v, cx, 388.0, 28.0, rgb(0.95, 0.97, 1.0));
        }

        let pulse = 0.72 + 0.28 * (t * 3.4).sin();
        text_centered(
            &self.bold,
            "ENTER / CLIC para reiniciar la misión",
            W / 2.0,
            490.0,
            24.0,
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
    }

    fn draw_victory(&self, t: f32) {
        dim_screen(0.82);
        draw_rectangle(0.0, 0.0, W, 170.0, Color::new(0.03, 0.22, 0.3, 0.2));
        // Resplandor tras el título
        for i in (1..=5).rev() {
            draw_ellipse(W / 2.0, 118.0, 190.0 + i as f32 * 46.0, 28.0 + i as f32 * 12.0, 0.0, alpha(cyan(), 0.035));
        }
        text_centered(&self.bold, "NEXUS DESTRUIDO", W / 2.0, 132.0, 58.0, cyan());
        text_centered(
            &self.bold,
            "ZONA 1 COMPLETADA  ·  FRAGMENTO DE MEMORIA RECUPERADO",
            W / 2.0,
            170.0,
            18.0,
            yellow(),
        );

        panel(
            160.0,
            198.0,
            960.0,
            252.0,
            Color::new(0.035, 0.05, 0.072, 0.95),
            alpha(cyan(), 0.4),
        );
        draw_rectangle(160.0, 198.0, 960.0, 3.0, cyan());
        draw_poly(188.0, 224.0, 4, 6.0, 0.0, yellow());
        text(&self.font, "FRAGMENTO DE MEMORIA — NEXUS", 202.0, 230.0, 13.0, alpha(yellow(), 0.9));
        draw_wrapped_centered(
            &self.font,
            VICTORY_LORE,
            W / 2.0,
            278.0,
            860.0,
            22.0,
            34.0,
            rgb(0.9, 0.94, 0.98),
        );

        let stats = format!(
            "Tiempo {}   ·   Bajas {}   ·   Nivel {}   ·   Zona 1 / 5",
            fmt_time(self.elapsed),
            self.kills,
            self.player.level
        );
        text_centered(&self.bold, &stats, W / 2.0, 492.0, 20.0, rgb(0.92, 0.95, 0.98));
        text_centered(
            &self.font,
            "Próximas zonas: ATHENA, GENESIS, OBLIVION y ETERNUM.",
            W / 2.0,
            526.0,
            16.0,
            alpha(dim(), 0.82),
        );

        let pulse = 0.72 + 0.28 * (t * 3.2).sin();
        text_centered(
            &self.bold,
            "ENTER / CLIC para volver al título",
            W / 2.0,
            606.0,
            24.0,
            alpha(yellow(), pulse),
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


