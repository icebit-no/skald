//! The states drawn in a theme: the plate, then each state on screen at its alpha (docs/design.md,
//! Overlay). The layout follows the drawings of round 2, in the pill's own points.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::{FontWeight, RenderImage, Rgba};
use skald_core::config::{HoldKey, Language};

use crate::bars::{HIGHEST_BAR, LIVE_BARS, LOWEST_BAR, LiveBar};
use crate::geometry::{
    CARVED_PITCH, H, LIVE_PITCH, MIDDLE, RUNE_HEIGHT, RUNE_STROKE, RUNE_WIDTH, W,
};
use crate::paint::{Painter, Type};
use crate::pill::{Look, Scene};
use crate::text;
use crate::texture::MARGIN;
use crate::theme::{ACRYLIC_RADIUS, Chisel, Ember, Ink, Keycap, Plate, Style, Title, color};
use skald_core::futhark::Mark;

/// Where things stand along the pill for a style.
struct Layout {
    pad: f32,
    dot: f32,
    time: f32,
    bars: f32,
    right: f32,
}

impl Layout {
    fn of(style: &Style) -> Self {
        let pad = style.pad;
        let time = pad + style.time_at;
        Self {
            pad,
            dot: pad + style.dot_at,
            time,
            bars: time + 3.0 * style.digit + style.colon + style.head_gap,
            right: W - pad,
        }
    }

    /// A recording bar's left edge, `from_right` pitches left of where bars enter.
    fn live_bar(&self, from_right: f32) -> f32 {
        self.bars + (LIVE_BARS as f32 - 1.0) * LIVE_PITCH - from_right * LIVE_PITCH
    }

    /// A carved slot's left edge.
    fn slot(&self, slot: usize) -> f32 {
        self.pad + slot as f32 * CARVED_PITCH
    }

    /// The left edge of a bar `width` wide standing in the middle of a carved slot, or as `narrow` goes to 1,
    /// where the slots stand as close as the recording's bars.
    fn slot_bar(&self, slot: usize, width: f32, narrow: f32) -> f32 {
        let pitch = lerp(CARVED_PITCH, LIVE_PITCH, narrow);
        self.pad + slot as f32 * pitch + (pitch - width) / 2.0
    }
}

/// The plate's face, rendered for the window's scale.
pub(crate) struct Face {
    pub image: Arc<RenderImage>,
}

/// What is behind the pill: the overlay's window, which gives Rund the system's material and System on
/// Windows its acrylic and on macOS its Liquid Glass, or another window, where that material is flattened
/// to one colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Behind {
    Material,
    Window,
}

/// How much of what the pill shows is a message, from 0 to 1, as one state gives way to the next: System's
/// box draws a message's border and title in its quieter colours.
pub(crate) fn message_share(scene: &Scene) -> f32 {
    scene
        .layers
        .iter()
        .filter(|layer| !matches!(layer.look, Look::Recording { .. } | Look::Carving { .. }))
        .map(|layer| layer.alpha)
        .sum::<f32>()
        .clamp(0.0, 1.0)
}

/// The pill's ground: the plate, the glass or the box. `message` is how much of what it shows is a message.
pub(crate) fn plate(
    painter: &mut Painter,
    style: &Style,
    face: Option<&Face>,
    behind: Behind,
    message: f32,
) {
    let whole = (0.0, 0.0, W, H);
    match style.plate {
        Plate::Oak | Plate::Iron => {
            let radius = if matches!(style.plate, Plate::Oak) {
                7.0
            } else {
                H / 2.0
            };
            painter.shadows(
                whole,
                radius,
                &[(15.0, 6.0, color(0, 0.4)), (2.5, 1.0, color(0, 0.5))],
            );
            if let Some(face) = face {
                let area = (-MARGIN, -MARGIN, W + 2.0 * MARGIN, H + 2.0 * MARGIN);
                painter.image(area, face.image.clone());
            }
            if matches!(style.plate, Plate::Iron) {
                serpents(painter);
                rivets(painter);
            }
        }
        Plate::Glass {
            material,
            tint,
            edge,
            rim,
        } => {
            painter.shadows(whole, H / 2.0, &[(22.0, 8.0, color(0, 0.26))]);
            if behind == Behind::Window {
                painter.rounded(0.0, 0.0, W, H, H / 2.0, material);
            }
            painter.framed(whole, H / 2.0, tint, (1.2, rim));
            let around = (-0.5, -0.5, W + 1.0, H + 1.0);
            painter.framed(around, H / 2.0 + 0.5, color(0, 0.0), (1.0, edge));
        }
        Plate::Box {
            background,
            border,
            quiet_border,
            radius,
            title,
        } => boxed(
            painter,
            style,
            background,
            mix(border, quiet_border, message),
            radius,
            title.map(|title| (title, mix(title.color, title.quiet_color, message))),
        ),
        Plate::Acrylic {
            material,
            tint,
            stroke,
            shadow,
        } => {
            if behind == Behind::Window {
                // The flyout's shadow, as Windows draws one: soft and dropped a little.
                painter.shadows(whole, ACRYLIC_RADIUS, &[(16.0, 8.0, shadow)]);
                painter.rounded(0.0, 0.0, W, H, ACRYLIC_RADIUS, material);
            } else {
                painter.rounded(0.0, 0.0, W, H, ACRYLIC_RADIUS, tint);
            }
            painter.framed(whole, ACRYLIC_RADIUS, color(0, 0.0), (1.0, stroke));
        }
        // Behind the overlay AppKit's glass is the whole plate, rim and all; elsewhere it is drawn
        // flattened, its rim lit from above.
        Plate::LiquidGlass {
            material,
            edge,
            rim,
            shadow,
        } => {
            if behind == Behind::Window {
                painter.shadows(whole, H / 2.0, &[(22.0, 8.0, shadow)]);
                painter.rounded(0.0, 0.0, W, H, H / 2.0, material);
                painter.framed(whole, H / 2.0, color(0, 0.0), (1.0, edge));
                painter.clip(-1.0, -1.0, W + 2.0, H / 2.0 + 1.0, |painter| {
                    let inside = (0.5, 0.5, W - 1.0, H - 1.0);
                    painter.framed(inside, H / 2.0 - 0.5, color(0, 0.0), (1.0, rim));
                });
            }
        }
    }
}

/// The box's border, as the window manager draws a window's.
const BOX_BORDER: f32 = 2.0;
/// «skald» in the top border: its size, where it starts and the room on either side of it.
const TITLE_SIZE: f32 = 9.0;
const TITLE_AT: f32 = 12.5;
const TITLE_ROOM: f32 = 4.0;

/// System's box on Omarchy: its background, the border, and «skald» cut into the top border at the left.
fn boxed(
    painter: &mut Painter,
    style: &Style,
    background: Rgba,
    border: Rgba,
    radius: f32,
    title: Option<(Title, Rgba)>,
) {
    let whole = (0.0, 0.0, W, H);
    let Some((title, words)) = title else {
        painter.framed(whole, radius, background, (BOX_BORDER, border));
        return;
    };
    let look = Type {
        family: style.family,
        size: TITLE_SIZE,
        weight: FontWeight::NORMAL,
        figures: false,
    };
    let left = TITLE_AT;
    let right = left + TITLE_ROOM + painter.measure(TITLE, look) + TITLE_ROOM;
    painter.rounded(0.0, 0.0, W, H, radius, background);
    // The border everywhere but where the title cuts the top of it.
    let frame = |painter: &mut Painter<'_>| {
        painter.framed(whole, radius, color(0, 0.0), (BOX_BORDER, border));
    };
    painter.clip(-1.0, -1.0, left + 1.0, H + 2.0, frame);
    painter.clip(right, -1.0, W - right + 1.0, H + 2.0, frame);
    painter.clip(left, BOX_BORDER, right - left, H, frame);
    // The title stands on the box's own ground, centred on the border's line; above the box it brings that
    // ground with it.
    let middle = BOX_BORDER / 2.0;
    let half = (TITLE_SIZE + 3.5) / 2.0;
    painter.rect(
        left,
        middle - half,
        right - left,
        half - middle,
        title.ground,
    );
    painter.text(
        TITLE,
        look,
        left + TITLE_ROOM,
        middle + TITLE_SIZE * 0.36,
        words,
    );
}

/// The app's name as System's box titles itself.
const TITLE: &str = "skald";

/// The colour `amount` of the way from `from` to `to`.
fn mix(from: Rgba, to: Rgba, amount: f32) -> Rgba {
    let amount = amount.clamp(0.0, 1.0);
    let lerp = |a: f32, b: f32| a + (b - a) * amount;
    Rgba {
        r: lerp(from.r, to.r),
        g: lerp(from.g, to.g),
        b: lerp(from.b, to.b),
        a: lerp(from.a, to.a),
    }
}

/// The key held to talk, as the recording hint names it: ⌘ drawn on macOS, any other in a short word as
/// the key is labelled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HeldKey {
    Command,
    Named(&'static str),
}

const FUNCTION_KEYS: [&str; 19] = [
    "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "F13", "F14", "F15",
    "F16", "F17", "F18", "F19",
];

impl HeldKey {
    /// The key the configuration names; one this version does not know is the system's own, as the key
    /// listener takes it.
    pub(crate) fn of(key: &HoldKey) -> Self {
        let mac = cfg!(target_os = "macos");
        match key {
            HoldKey::RightCommand | HoldKey::LeftCommand if mac => HeldKey::Command,
            HoldKey::RightCommand | HoldKey::LeftCommand if cfg!(windows) => HeldKey::Named("Win"),
            HoldKey::RightCommand | HoldKey::LeftCommand => HeldKey::Named("Super"),
            HoldKey::RightControl | HoldKey::LeftControl => HeldKey::Named("Ctrl"),
            HoldKey::RightShift | HoldKey::LeftShift => HeldKey::Named("Shift"),
            HoldKey::RightOption | HoldKey::LeftOption if mac => HeldKey::Named("Option"),
            HoldKey::RightOption => HeldKey::Named("Alt Gr"),
            HoldKey::LeftOption => HeldKey::Named("Alt"),
            HoldKey::Fn => HeldKey::Named("fn"),
            HoldKey::Function(number) => usize::from(*number)
                .checked_sub(1)
                .and_then(|index| FUNCTION_KEYS.get(index))
                .map_or_else(
                    || HeldKey::of(&HoldKey::default()),
                    |name| HeldKey::Named(name),
                ),
            HoldKey::Unknown(_) => HeldKey::of(&HoldKey::default()),
        }
    }

    /// The word the hint names it with; ⌘ is drawn instead.
    fn word(self) -> &'static str {
        match self {
            HeldKey::Command => "⌘",
            HeldKey::Named(word) => word,
        }
    }
}

/// The states on screen, with their words in `say`, bokmål or nynorsk (D-66).
pub(crate) fn states(
    painter: &mut Painter,
    scene: &Scene,
    style: &Style,
    runes: bool,
    key: HeldKey,
    say: Language,
) {
    let layout = Layout::of(style);
    for layer in &scene.layers {
        painter.alpha = layer.alpha;
        match &layer.look {
            Look::Recording {
                hands_free,
                elapsed,
                pulse,
                bars,
            } => {
                head(painter, style, &layout, *elapsed, *hands_free, *pulse, 1.0);
                let end = bars_end(painter, style, &layout, *hands_free, key, say);
                live_bars(painter, style, &layout, bars, end);
                hint(painter, style, &layout, *hands_free, key, say, 1.0);
            }
            Look::Carving {
                hands_free,
                elapsed,
                head: head_alpha,
                label,
                waits,
                rister,
                fold,
                narrow,
                from,
                to,
                chisel,
                runes: carved,
            } => {
                let carving = Carving {
                    fold: *fold,
                    narrow: *narrow,
                    from,
                    to,
                    chisel: *chisel,
                    runes: carved.filter(|_| runes),
                };
                head(
                    painter,
                    style,
                    &layout,
                    *elapsed,
                    *hands_free,
                    0.5,
                    *head_alpha,
                );
                carve(painter, style, &layout, &carving);
                hint(painter, style, &layout, *hands_free, key, say, 1.0 - label);
                work_words(painter, style, &layout, loading_model(say), *waits);
                work_words(painter, style, &layout, RISTER, *rister);
            }
            look => {
                if let Some(words) = Message::of(look, say) {
                    message(painter, style, &layout, &words);
                }
            }
        }
    }
}

/// A state that is words alone (docs/design.md, Overlay): the first part strong, the rest quiet.
#[derive(Debug, PartialEq)]
struct Message<'a> {
    first: &'a str,
    /// The first part stays whole and the rest is cut to fit; otherwise the first part, a microphone's
    /// name, is cut.
    first_fixed: bool,
    rest: String,
}

impl<'a> Message<'a> {
    fn of(look: &Look<'a>, say: Language) -> Option<Self> {
        let fixed = |first, rest: &str| {
            Some(Self {
                first,
                first_fixed: true,
                rest: rest.to_owned(),
            })
        };
        match look {
            Look::HeardNothing { microphone } => fixed(
                say.pick("Hørte ingenting", "Høyrde ingenting"),
                &say.pick(
                    format!(" · lyttet på {microphone}"),
                    format!(" · lytta på {microphone}"),
                ),
            ),
            Look::MicrophoneChanged { microphone } => Some(Self {
                first: microphone,
                first_fixed: false,
                rest: say
                    .pick(" · koblet til, brukes nå", " · kopla til, blir brukt no")
                    .to_owned(),
            }),
            Look::NotInserted => fixed(
                say.pick("Ikke satt inn", "Ikkje sett inn"),
                say.pick(" · ligger i Siste tekster", " · ligg i Siste tekstar"),
            ),
            Look::AdministratorWindow => fixed(
                say.pick("Administratorvindu", "Administratorvindauge"),
                say.pick(" · ligger i Siste tekster", " · ligg i Siste tekstar"),
            ),
            Look::TranscriptionFailed => fixed(
                say.pick("Transkriberingen feilet", "Transkriberinga feila"),
                "",
            ),
            Look::NoMicrophone => fixed(
                say.pick(
                    "Ingen mikrofon er koblet til",
                    "Ingen mikrofon er kopla til",
                ),
                "",
            ),
            Look::MicrophoneNotOpened { microphone } => Some(Self {
                first: microphone,
                first_fixed: false,
                rest: say
                    .pick(" · kunne ikke åpnes", " · kunne ikkje opnast")
                    .to_owned(),
            }),
            Look::Recording { .. } | Look::Carving { .. } => None,
        }
    }
}

fn faded(painter: &mut Painter, alpha: f32, draw: impl FnOnce(&mut Painter)) {
    if alpha <= 0.0 {
        return;
    }
    let before = painter.alpha;
    painter.alpha *= alpha;
    draw(painter);
    painter.alpha = before;
}

fn look(style: &Style, weight: FontWeight) -> Type {
    Type {
        family: style.family,
        size: style.size,
        weight,
        figures: false,
    }
}

/// Text with the theme's shadow under it.
fn words(
    painter: &mut Painter,
    style: &Style,
    text: &str,
    x: f32,
    color: Rgba,
    weight: FontWeight,
) -> f32 {
    words_in(painter, style, text, x, color, look(style, weight))
}

fn words_in(
    painter: &mut Painter,
    style: &Style,
    text: &str,
    x: f32,
    color: Rgba,
    look: Type,
) -> f32 {
    words_at(painter, style, text, x, style.baseline, color, look)
}

/// Text on its own baseline, with the theme's shadow under it.
fn words_at(
    painter: &mut Painter,
    style: &Style,
    text: &str,
    x: f32,
    baseline: f32,
    color: Rgba,
    look: Type,
) -> f32 {
    if let Some(shadow) = style.text_shadow {
        painter.text(text, look, x, baseline + 0.8, shadow);
    }
    painter.text(text, look, x, baseline, color)
}

/// The dot, or the padlock in a hands-free take, and the elapsed time.
fn head(
    painter: &mut Painter,
    style: &Style,
    layout: &Layout,
    elapsed: Duration,
    hands_free: bool,
    pulse: f32,
    alpha: f32,
) {
    faded(painter, alpha, |painter| {
        if hands_free {
            padlock(painter, style, layout.dot, MIDDLE - 0.6);
        } else {
            ember(painter, style, layout.dot, MIDDLE, pulse);
        }
        let figures = Type {
            figures: true,
            size: style.time_size,
            ..look(style, style.strong)
        };
        // A larger time stands on a lower baseline, so it stays centred on the pill.
        let baseline = style.baseline + (style.time_size - style.size) * 0.36;
        let mut x = layout.time;
        for digit in text::elapsed(elapsed).chars() {
            let slot = if digit == ':' {
                style.colon
            } else {
                style.digit
            };
            let glyph = digit.to_string();
            let width = painter.measure(&glyph, figures);
            words_at(
                painter,
                style,
                &glyph,
                x + (slot - width) / 2.0,
                baseline,
                style.text,
                figures,
            );
            x += slot;
        }
    });
}

fn ember(painter: &mut Painter, style: &Style, x: f32, y: f32, pulse: f32) {
    match &style.ember {
        Ember::Square { red, .. } => {
            let side = SQUARE_DOT;
            painter.rect(x - side / 2.0, y - side / 2.0, side, side, *red);
        }
        Ember::Fluent { red, .. } => painter.circle(x, y, 5.0, *red),
        Ember::Mac { red, .. } => painter.circle(x, y, 4.5, *red),
        Ember::Flat { red } => {
            let mut halo = *red;
            halo.a *= 0.1 + 0.2 * pulse;
            painter.circle(x, y, 8.5, halo);
            painter.circle(x, y, 4.5, *red);
        }
        Ember::Glowing { burnt_ring } => {
            if let Some(ring) = burnt_ring {
                painter.circle(x, y, 6.4, *ring);
            }
            // GPUI has no radial gradient: the glow is rings of falling strength.
            let strength = 0.2 + 0.34 * pulse;
            const RINGS: usize = 8;
            for ring in 0..RINGS {
                let radius = 12.0 * (RINGS - ring) as f32 / RINGS as f32;
                painter.circle(x, y, radius, color(0xe2664e, strength / RINGS as f32 * 1.6));
            }
            painter.circle(x, y, 4.4, color(0xc2412d, 1.0));
            painter.circle(x - 0.3, y - 0.3, 3.6, color(0xe2664e, 1.0));
            let hot = 1.4 + 1.4 * pulse;
            painter.circle(x - 0.8, y - 0.8, hot + 0.6, color(0xffc9a1, 0.45));
            painter.circle(x - 0.8, y - 0.8, hot, color(0xffc9a1, 0.9));
        }
    }
}

fn padlock(painter: &mut Painter, style: &Style, x: f32, y: f32) {
    match style.ember {
        Ember::Square { lock, .. } => return outlined_padlock(painter, lock, x, y),
        Ember::Fluent { lock, .. } => return fluent_padlock(painter, lock, x, y),
        Ember::Flat { .. } | Ember::Mac { .. } | Ember::Glowing { .. } => {}
    }
    let shackle: Vec<(f32, f32)> = [(x - 2.9, y - 0.6)]
        .into_iter()
        .chain(arc((x, y - 3.0), 2.9, PI, TAU, 10))
        .chain([(x + 2.9, y - 0.6)])
        .collect();
    let (body_radius, metal) = match &style.ember {
        Ember::Flat { red } | Ember::Square { red, .. } | Ember::Fluent { red, .. } => (2.0, *red),
        Ember::Mac { lock, .. } => (2.0, *lock),
        Ember::Glowing { burnt_ring } => {
            if burnt_ring.is_some() {
                painter.circle(x, y + 0.6, 8.0, color(0x0c0602, 0.5));
            }
            let shadow = color(0, 0.55);
            painter.stroke(&[&shackle], 2.0, (-0.4, -0.4), shadow);
            painter.rounded(x - 4.7 - 0.4, y - 1.1 - 0.4, 9.4, 7.3, 1.4, shadow);
            (1.4, color(0xe2664e, 1.0))
        }
    };
    painter.stroke(&[&shackle], 1.6, (0.0, 0.0), metal);
    painter.rounded(x - 4.7, y - 1.1, 9.4, 7.3, body_radius, metal);
    if matches!(style.ember, Ember::Glowing { .. }) {
        painter.circle(x, y + 2.5, 1.0, color(0x140a06, 0.8));
    }
}

/// The side of System's square dot on Omarchy.
const SQUARE_DOT: f32 = 7.6;

/// A padlock in outline, as System draws it on Omarchy: a square body and a round shackle, centred on `x`
/// and `y`.
fn outlined_padlock(painter: &mut Painter, lock: Rgba, x: f32, y: f32) {
    let (width, height, stroke) = (11.1, 12.5, 1.4);
    let (left, top) = (x - width / 2.0, y - height / 2.0);
    let body = (left + 0.7, top + 5.55, width - 1.4, 6.25);
    painter.framed(body, 0.0, color(0, 0.0), (stroke, lock));
    let (inner, outer) = (left + 2.8, left + width - 2.8);
    let centre = ((inner + outer) / 2.0, top + 3.5);
    let shackle: Vec<(f32, f32)> = [(inner, body.1)]
        .into_iter()
        .chain(arc(centre, (outer - inner) / 2.0, PI, TAU, 12))
        .chain([(outer, body.1)])
        .collect();
    painter.stroke(&[&shackle], stroke, (0.0, 0.0), lock);
}

/// A padlock in outline as Fluent draws one, 16 pt wide and 18 tall around `x` and `y`: a body with rounded
/// corners and a round shackle, its strokes 1.6 pt.
fn fluent_padlock(painter: &mut Painter, lock: Rgba, x: f32, y: f32) {
    let stroke = 1.6;
    let (left, top) = (x - 8.0, y - 9.0);
    let body = (left + 1.5, top + 8.0, 13.0, 9.0);
    painter.framed(body, 2.0, color(0, 0.0), (stroke, lock));
    let (inner, outer) = (left + 4.5, left + 11.5);
    let centre = (left + 8.0, top + 5.5);
    let shackle: Vec<(f32, f32)> = [(inner, body.1 + stroke / 2.0)]
        .into_iter()
        .chain(arc(centre, 3.5, PI, TAU, 12))
        .chain([(outer, body.1 + stroke / 2.0)])
        .collect();
    painter.stroke(&[&shackle], stroke, (0.0, 0.0), lock);
}

/// Points along a circle from `start` to `end`, angles clockwise on screen from the right.
fn arc(
    centre: (f32, f32),
    radius: f32,
    start: f32,
    end: f32,
    steps: usize,
) -> impl Iterator<Item = (f32, f32)> {
    (0..=steps).map(move |step| {
        let angle = start + (end - start) * step as f32 / steps as f32;
        (
            centre.0 + radius * angle.cos(),
            centre.1 + radius * angle.sin(),
        )
    })
}

fn bar(painter: &mut Painter, ink: &Ink, x: f32, height: f32, width: f32) {
    let y = MIDDLE - height / 2.0;
    match ink {
        Ink::Flat(color) => painter.rounded(x, y, width, height, 1.5, *color),
        Ink::Block(color) => {
            let height = block_height(height);
            painter.rect(x, BLOCK_BASE - height, width, height, *color);
        }
        Ink::Layered(layers) => {
            for layer in layers {
                let layer_width = width * layer.width_factor + layer.width_added;
                painter.rect(
                    x + (width - layer_width) / 2.0 + layer.dx,
                    y - layer.width_added / 2.0 + layer.dy,
                    layer_width,
                    height + layer.width_added,
                    layer.color,
                );
            }
        }
    }
}

/// The line block bars stand on: the bottom of the highest bar centred on the pill.
const BLOCK_BASE: f32 = MIDDLE + HIGHEST_BAR / 2.0;

/// A bar's height as one of the eight block characters ▁▂▃▄▅▆▇█ would draw it: the highest bar is █, and each
/// step down is an eighth of it.
fn block_height(height: f32) -> f32 {
    let step = HIGHEST_BAR / 8.0;
    let share = ((height - LOWEST_BAR) / (HIGHEST_BAR - LOWEST_BAR)).clamp(0.0, 1.0);
    step * (1.0 + (share * 7.0).round())
}

/// A bar in `ink` while it gives way to `to`, `amount` of the way, for a flat colour; other inks change at
/// once.
fn toward(ink: &Ink, to: &Ink, amount: f32) -> Ink {
    match (ink, to) {
        (Ink::Block(from), Ink::Block(to)) => Ink::Block(mix(*from, *to, amount)),
        (Ink::Flat(from), Ink::Flat(to)) => Ink::Flat(mix(*from, *to, amount)),
        _ => to.clone(),
    }
}

/// The room kept between the recording bars and a hint named in words.
const HINT_GAP: f32 = 8.0;

/// Where the recording bars end so the hint beside them stays clear. Drawn keys fit beside every bar; a
/// hint named in words can reach further, and the oldest bars give way to it.
fn bars_end(
    painter: &mut Painter,
    style: &Style,
    layout: &Layout,
    hands_free: bool,
    key: HeldKey,
    say: Language,
) -> f32 {
    if let Some(caps) = style.keycaps {
        return keycap_hint_left(painter, style, layout, caps, hands_free, key, say) - HINT_GAP;
    }
    if keys_drawn(hands_free, key) {
        return f32::INFINITY;
    }
    worded_hint_left(painter, style, layout, hands_free, key, say) - HINT_GAP
}

fn live_bars(painter: &mut Painter, style: &Style, layout: &Layout, bars: &[LiveBar], end: f32) {
    let left = layout.bars - 1.0;
    let right = (layout.live_bar(0.0) + style.bar_width + 1.0).min(end);
    painter.clip_across(left, right, |painter| {
        for live in bars {
            bar(
                painter,
                &style.bar,
                layout.live_bar(live.from_right),
                live.height,
                style.bar_width,
            );
        }
    });
}

struct Carving<'a> {
    fold: f32,
    narrow: f32,
    from: &'a [LiveBar],
    to: &'a [f32],
    chisel: f32,
    runes: Option<&'a [Mark]>,
}

/// The bars folding into the take, and behind the chisel the runes, or the bars it has passed.
fn carve(painter: &mut Painter, style: &Style, layout: &Layout, carving: &Carving) {
    let mut edge = layout.pad - 2.0 + carving.chisel * (LIVE_BARS as f32 * CARVED_PITCH + 2.0);
    if matches!(style.chisel, Chisel::Block(_)) {
        // A block cursor steps from slot to slot, as a terminal's does, and stands on the next bar.
        let slots = ((edge - layout.pad) / CARVED_PITCH).floor();
        edge = layout.pad + slots.clamp(0.0, LIVE_BARS as f32) * CARVED_PITCH;
    }
    let folded = |slot: usize| {
        let from = carving.from[slot];
        let height = lerp(from.height, carving.to[slot], carving.fold);
        let x = lerp(
            layout.live_bar(from.from_right),
            layout.slot_bar(slot, style.bar_width, carving.narrow),
            carving.fold,
        );
        (x, height)
    };
    // The recording's bars take the colour of the bars still to carve as they fold.
    let ahead = toward(&style.bar, &style.ahead, carving.fold);
    painter.clip_across(edge, W, |painter| {
        for slot in 0..carving.from.len().min(carving.to.len()) {
            let (x, height) = folded(slot);
            bar(painter, &ahead, x, height, style.bar_width);
        }
    });
    if carving.chisel <= 0.0 {
        return;
    }
    painter.clip_across(0.0, edge, |painter| match carving.runes {
        Some(runes) => {
            for (slot, mark) in runes.iter().enumerate() {
                rune(
                    painter,
                    style,
                    *mark,
                    layout.slot(slot) + 0.5,
                    MIDDLE - RUNE_HEIGHT / 2.0,
                );
            }
        }
        None => {
            for slot in 0..carving.from.len().min(carving.to.len()) {
                let (x, height) = folded(slot);
                bar(painter, &style.passed, x, height, style.bar_width);
            }
        }
    });
    if carving.chisel < 1.0 {
        chisel(painter, style, edge);
    }
}

fn rune(painter: &mut Painter, style: &Style, mark: Mark, x: f32, y: f32) {
    let rune = match mark {
        Mark::Rune(rune) => rune,
        Mark::WordDivider => {
            let (cx, cy, reach) = (
                x + RUNE_WIDTH / 2.0,
                y + RUNE_HEIGHT / 2.0,
                1.1 * 2f32.sqrt(),
            );
            let diamond = [
                (cx, cy - reach),
                (cx + reach, cy),
                (cx, cy + reach),
                (cx - reach, cy),
            ];
            painter.fill(&[&diamond], style.word_divider);
            return;
        }
    };
    let strokes: Vec<Vec<(f32, f32)>> = rune
        .strokes()
        .iter()
        .map(|stroke| {
            stroke
                .outline(RUNE_WIDTH, RUNE_HEIGHT, RUNE_STROKE)
                .into_iter()
                .map(|(sx, sy)| (x + sx, y + sy))
                .collect()
        })
        .collect();
    let lines: Vec<&[(f32, f32)]> = strokes.iter().map(Vec::as_slice).collect();
    inked(painter, &style.rune, &lines, RUNE_STROKE);
}

fn inked(painter: &mut Painter, ink: &Ink, lines: &[&[(f32, f32)]], width: f32) {
    match ink {
        Ink::Flat(color) | Ink::Block(color) => painter.stroke(lines, width, (0.0, 0.0), *color),
        Ink::Layered(layers) => {
            for layer in layers {
                let layer_width = width * layer.width_factor + layer.width_added;
                painter.stroke(lines, layer_width, (layer.dx, layer.dy), layer.color);
            }
        }
    }
}

fn chisel(painter: &mut Painter, style: &Style, x: f32) {
    let (top, bottom) = style.chisel_span;
    let height = bottom - top;
    match style.chisel {
        Chisel::Glow => {
            let glow = color(0xf0c674, 0.34);
            let clear = color(0xf0c674, 0.0);
            painter.shade_across(x - 9.0, top, 9.0, height, clear, glow);
            painter.shade_across(x, top, 9.0, height, glow, clear);
            painter.rect(x - 0.8, top, 1.6, height, color(0xffe2a0, 1.0));
        }
        Chisel::Knife => {
            painter.rect(x + 0.7, top, 1.3, height, color(0, 0.45));
            painter.rect(x - 0.7, top, 1.4, height, color(0xfff0c6, 1.0));
        }
        Chisel::Line(line) => painter.rounded(x - 1.0, top, 2.0, height, 1.0, line),
        // `x` is the slot's left edge; the cursor fills the slot, as a terminal's fills its cell, so it
        // stands out from the bars beside it.
        Chisel::Block(cursor) => painter.rect(x + 0.5, top, CARVED_PITCH - 1.0, height, cursor),
    }
}

/// The hands-free chord where its keys are named in words.
const HANDS_FREE_KEYS: &str = if cfg!(windows) {
    "Ctrl+Win+X"
} else {
    "Ctrl+Super+X"
};

/// The word before the key to let go of: «slipp», «slepp» in nynorsk.
fn let_go(say: Language) -> &'static str {
    say.pick("slipp", "slepp")
}

/// The word after the chord that stops a hands-free take: «stopper», «stoppar» in nynorsk.
fn stops(say: Language) -> &'static str {
    say.pick("stopper", "stoppar")
}

/// At the right end, the key to let go of: «slipp ⌘» with ⌘ drawn, or «slipp Ctrl», «slipp F13» in words. In a
/// hands-free take the chord that stops it: drawn on macOS, «⌃⌘X stopper»; in words on Windows and Linux,
/// «Ctrl+Win+X stopper» or «Ctrl+Super+X stopper». In nynorsk «slepp» and «stoppar».
fn hint(
    painter: &mut Painter,
    style: &Style,
    layout: &Layout,
    hands_free: bool,
    key: HeldKey,
    say: Language,
    alpha: f32,
) {
    faded(painter, alpha, |painter| {
        if let Some(caps) = style.keycaps {
            keycap_hint(painter, style, layout, caps, hands_free, key, say);
        } else if keys_drawn(hands_free, key) {
            drawn_hint(painter, style, layout, hands_free, say);
        } else {
            worded_hint(painter, style, layout, hands_free, key, say);
        }
    });
}

/// One piece of a hint whose keys are key caps: a quiet word, a key named in its cap, or keys drawn in a
/// cap as macOS draws them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece {
    Word(&'static str),
    Key(&'static str),
    Drawn(Drawn),
}

/// Keys drawn in one cap: ⌘, or the chord ⌃⌘X that stops a hands-free take on macOS.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Drawn {
    Command,
    StopChord,
}

/// «slipp [Ctrl]», or for a hands-free take «[Ctrl] [Win] [X] stopper»; on macOS «slipp [⌘]» and
/// «[⌃⌘X] stopper», the keys drawn.
fn keycap_pieces(hands_free: bool, key: HeldKey, say: Language) -> Vec<Piece> {
    match (hands_free, keys_drawn(hands_free, key)) {
        (true, true) => vec![Piece::Drawn(Drawn::StopChord), Piece::Word(stops(say))],
        (true, false) => HANDS_FREE_KEYS
            .split('+')
            .map(Piece::Key)
            .chain([Piece::Word(stops(say))])
            .collect(),
        (false, true) => vec![Piece::Word(let_go(say)), Piece::Drawn(Drawn::Command)],
        (false, false) => vec![Piece::Word(let_go(say)), Piece::Key(key.word())],
    }
}

/// Between two caps, and between a cap and a word.
const KEYCAP_GAP: f32 = 4.0;
const KEYCAP_WORD_GAP: f32 = 6.0;

/// The room a drawn ⌘ and ⌃ take, and between the keys of the chord.
const COMMAND_SLOT: f32 = 11.2;
const CONTROL_SLOT: f32 = 7.0;
const CHORD_GAP: f32 = 2.0;

/// The type of a key's name in its cap, a point smaller than the theme's.
fn keycap_type(style: &Style) -> Type {
    Type {
        size: style.size - 1.0,
        ..look(style, FontWeight::NORMAL)
    }
}

/// How wide drawn keys are, from the left of the first to the right of the last.
fn drawn_width(painter: &mut Painter, style: &Style, drawn: Drawn) -> f32 {
    match drawn {
        Drawn::Command => COMMAND_SLOT,
        Drawn::StopChord => {
            CONTROL_SLOT
                + CHORD_GAP
                + COMMAND_SLOT
                + CHORD_GAP
                + painter.measure("X", keycap_type(style))
        }
    }
}

/// Each piece with its width, and the room between it and the one before.
fn keycap_layout(
    painter: &mut Painter,
    style: &Style,
    caps: Keycap,
    pieces: &[Piece],
) -> Vec<(Piece, f32, f32)> {
    let mut before: Option<Piece> = None;
    pieces
        .iter()
        .map(|&piece| {
            let width = match piece {
                Piece::Word(word) => painter.measure(word, look(style, FontWeight::NORMAL)),
                Piece::Key(name) => painter.measure(name, keycap_type(style)) + 2.0 * caps.pad,
                Piece::Drawn(drawn) => drawn_width(painter, style, drawn) + 2.0 * caps.pad,
            };
            let gap = match (before, piece) {
                (None, _) => 0.0,
                (Some(Piece::Word(_)), _) | (_, Piece::Word(_)) => KEYCAP_WORD_GAP,
                // Two caps side by side.
                _ => KEYCAP_GAP,
            };
            before = Some(piece);
            (piece, width, gap)
        })
        .collect()
}

fn keycap_hint_left(
    painter: &mut Painter,
    style: &Style,
    layout: &Layout,
    caps: Keycap,
    hands_free: bool,
    key: HeldKey,
    say: Language,
) -> f32 {
    let pieces = keycap_pieces(hands_free, key, say);
    let width: f32 = keycap_layout(painter, style, caps, &pieces)
        .iter()
        .map(|(_, width, gap)| width + gap)
        .sum();
    layout.right - width
}

fn keycap_hint(
    painter: &mut Painter,
    style: &Style,
    layout: &Layout,
    caps: Keycap,
    hands_free: bool,
    key: HeldKey,
    say: Language,
) {
    let mut x = keycap_hint_left(painter, style, layout, caps, hands_free, key, say);
    let pieces = keycap_pieces(hands_free, key, say);
    for (piece, width, gap) in keycap_layout(painter, style, caps, &pieces) {
        x += gap;
        match piece {
            Piece::Word(word) => {
                words(
                    painter,
                    style,
                    word,
                    x,
                    style.quiet_text,
                    FontWeight::NORMAL,
                );
            }
            Piece::Key(_) | Piece::Drawn(_) => keycap(painter, style, caps, piece, x, width),
        }
        x += width;
    }
}

/// A key in its cap, `width` wide from `x`: the face, with a 1 pt edge, 2 pt at the bottom, as Windows
/// draws a key in its shortcut hints, or filled only, as macOS draws one.
fn keycap(painter: &mut Painter, style: &Style, caps: Keycap, piece: Piece, x: f32, width: f32) {
    let (height, radius) = (caps.height, caps.radius);
    let top = MIDDLE - height / 2.0;
    // The middle of the cap's face, above the thicker edge at the bottom where there is one.
    let centre = match caps.edge {
        Some(edge) => {
            painter.framed((x, top, width, height), radius, caps.face, (1.0, edge));
            painter.rect(
                x + radius,
                top + height - 2.0,
                width - 2.0 * radius,
                1.0,
                edge,
            );
            top + 1.0 + (height - 3.0) / 2.0
        }
        None => {
            painter.rounded(x, top, width, height, radius, caps.face);
            MIDDLE
        }
    };
    let look = keycap_type(style);
    let baseline = centre + look.size * 0.36;
    match piece {
        Piece::Key(name) => {
            let name_width = painter.measure(name, look);
            painter.text(
                name,
                look,
                x + (width - name_width) / 2.0,
                baseline,
                caps.text,
            );
        }
        Piece::Drawn(Drawn::Command) => command_key(painter, style, x + width / 2.0),
        Piece::Drawn(Drawn::StopChord) => {
            let mut x = x + caps.pad;
            control_key(painter, style, x + CONTROL_SLOT / 2.0);
            x += CONTROL_SLOT + CHORD_GAP;
            command_key(painter, style, x + COMMAND_SLOT / 2.0);
            x += COMMAND_SLOT + CHORD_GAP;
            painter.text("X", look, x, baseline, caps.text);
        }
        Piece::Word(_) => {}
    }
}

/// The info icon before a message: a circle in outline with an «i» in it, 18 pt across.
const MESSAGE_ICON: f32 = 18.0;
const MESSAGE_ICON_GAP: f32 = 10.0;

fn info_icon(painter: &mut Painter, icon: Rgba, x: f32) {
    let (cx, cy, stroke) = (x + MESSAGE_ICON / 2.0, MIDDLE, 1.5);
    let outer = 7.5 + stroke / 2.0;
    painter.framed(
        (cx - outer, cy - outer, 2.0 * outer, 2.0 * outer),
        outer,
        color(0, 0.0),
        (stroke, icon),
    );
    painter.rounded(cx - stroke / 2.0, cy - 1.0, stroke, 5.0, stroke / 2.0, icon);
    painter.circle(cx, cy - 3.8, 0.95, icon);
}

/// Whether the hint's keys are drawn, as macOS draws them, rather than named in words.
fn keys_drawn(hands_free: bool, key: HeldKey) -> bool {
    if hands_free {
        cfg!(target_os = "macos")
    } else {
        key == HeldKey::Command
    }
}

fn worded_hint_left(
    painter: &mut Painter,
    style: &Style,
    layout: &Layout,
    hands_free: bool,
    key: HeldKey,
    say: Language,
) -> f32 {
    let (quiet, keys) = if hands_free {
        (stops(say), HANDS_FREE_KEYS)
    } else {
        (let_go(say), key.word())
    };
    let quiet = painter.measure(quiet, look(style, FontWeight::NORMAL));
    let keys = painter.measure(keys, look(style, style.strong));
    layout.right - quiet - 5.0 - keys
}

fn worded_hint(
    painter: &mut Painter,
    style: &Style,
    layout: &Layout,
    hands_free: bool,
    held: HeldKey,
    say: Language,
) {
    let right = layout.right;
    if hands_free {
        let stopper = painter.measure(stops(say), look(style, FontWeight::NORMAL));
        let keys = painter.measure(HANDS_FREE_KEYS, look(style, style.strong));
        let x = right - stopper;
        words(
            painter,
            style,
            stops(say),
            x,
            style.quiet_text,
            FontWeight::NORMAL,
        );
        words(
            painter,
            style,
            HANDS_FREE_KEYS,
            x - 5.0 - keys,
            style.text,
            style.strong,
        );
    } else {
        let word = held.word();
        let key = painter.measure(word, look(style, style.strong));
        let slipp = painter.measure(let_go(say), look(style, FontWeight::NORMAL));
        words(painter, style, word, right - key, style.text, style.strong);
        words(
            painter,
            style,
            let_go(say),
            right - key - 5.0 - slipp,
            style.quiet_text,
            FontWeight::NORMAL,
        );
    }
}

/// The keys drawn as macOS draws them.
fn drawn_hint(
    painter: &mut Painter,
    style: &Style,
    layout: &Layout,
    hands_free: bool,
    say: Language,
) {
    let right = layout.right;
    if !hands_free {
        command_key(painter, style, right - 5.6);
        let width = painter.measure(let_go(say), look(style, FontWeight::NORMAL));
        words(
            painter,
            style,
            let_go(say),
            right - 16.5 - width,
            style.quiet_text,
            FontWeight::NORMAL,
        );
        return;
    }
    let stopper = painter.measure(stops(say), look(style, FontWeight::NORMAL));
    let key = painter.measure("X", look(style, style.strong));
    let mut x = right - stopper;
    words(
        painter,
        style,
        stops(say),
        x,
        style.quiet_text,
        FontWeight::NORMAL,
    );
    x -= 5.0 + key;
    words(painter, style, "X", x, style.text, style.strong);
    x -= 2.5 + 11.2;
    command_key(painter, style, x + 5.6);
    x -= 2.0 + 7.0;
    control_key(painter, style, x + 3.5);
}

/// «rister …» while the take is carved, in nynorsk as well: Nynorskordboka gives both «ristar» and
/// «rister».
const RISTER: &str = "rister …";

/// While the take waits for the model to load (D-111).
fn loading_model(say: Language) -> &'static str {
    say.pick("laster modellen …", "lastar modellen …")
}

/// What is done with the take, at the pill's right.
fn work_words(painter: &mut Painter, style: &Style, layout: &Layout, text: &str, alpha: f32) {
    faded(painter, alpha, |painter| {
        let width = painter.measure(text, look(style, FontWeight::NORMAL));
        words(
            painter,
            style,
            text,
            layout.right - width,
            style.quiet_text,
            FontWeight::NORMAL,
        );
    });
}

/// ⌘, drawn: the font may not have it.
fn command_key(painter: &mut Painter, style: &Style, x: f32) {
    let (q, r) = (1.95, 1.75);
    let o = q + r;
    let at = |points: Vec<(f32, f32)>| -> Vec<(f32, f32)> {
        points
            .into_iter()
            .map(|(px, py)| (x + px, MIDDLE + py))
            .collect()
    };
    let lines = [
        at(vec![(-o, -q), (o, -q)]),
        at(vec![(-o, q), (o, q)]),
        at(vec![(-q, -o), (-q, o)]),
        at(vec![(q, -o), (q, o)]),
        at(arc((-o, -o), r, FRAC_PI_2, TAU, 9).collect()),
        at(arc((o, -o), r, PI, PI * 2.5, 9).collect()),
        at(arc((o, o), r, PI * 1.5, PI * 3.0, 9).collect()),
        at(arc((-o, o), r, 0.0, PI * 1.5, 9).collect()),
    ];
    key_glyph(painter, style, &lines, 1.15);
}

/// ⌃, drawn.
fn control_key(painter: &mut Painter, style: &Style, x: f32) {
    let y = MIDDLE - 2.6;
    let caret = vec![(x - 3.1, y + 1.6), (x, y - 1.9), (x + 3.1, y + 1.6)];
    key_glyph(painter, style, &[caret], 1.3);
}

fn key_glyph(painter: &mut Painter, style: &Style, lines: &[Vec<(f32, f32)>], width: f32) {
    let lines: Vec<&[(f32, f32)]> = lines.iter().map(Vec::as_slice).collect();
    if let Some(shadow) = style.text_shadow {
        painter.stroke(&lines, width, (0.0, 0.8), shadow);
    }
    painter.stroke(&lines, width, (0.0, 0.0), style.text);
}

/// A message centred on the pill: its first part in the strong weight, the rest quieter. A first part
/// that is a name is cut to fit.
fn message(painter: &mut Painter, style: &Style, layout: &Layout, message: &Message) {
    let strong = look(style, style.strong);
    let quiet = look(style, FontWeight::NORMAL);
    let icon = style
        .message_icon
        .map_or(0.0, |_| MESSAGE_ICON + MESSAGE_ICON_GAP);
    let room = W - 2.0 * layout.pad - icon;
    let mut rest = message.rest.clone();
    let mut first = message.first.to_owned();
    let rest_width = painter.measure(&rest, quiet);
    if message.first_fixed {
        let first_width = painter.measure(&first, strong);
        if first_width + rest_width > room {
            // The fixed words stay; the microphone's name in the rest is cut.
            rest = text::cut(&rest, room - first_width, |candidate| {
                painter.measure(candidate, quiet)
            });
        }
    } else {
        first = text::cut(&first, room - rest_width, |candidate| {
            painter.measure(candidate, strong)
        });
    }
    let first_width = painter.measure(&first, strong);
    let rest_width = painter.measure(&rest, quiet);
    let mut x = (W - icon - first_width - rest_width) / 2.0;
    if let Some(color) = style.message_icon {
        info_icon(painter, color, x);
        x += icon;
    }
    words(painter, style, &first, x, style.text, style.strong);
    words(
        painter,
        style,
        &rest,
        x + first_width,
        style.quiet_text,
        FontWeight::NORMAL,
    );
}

fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

/// Smidd jern's gold edge: two Urnes-style serpents, each along one long edge, bending round one end and
/// biting the other's tail. The second is the first turned half a turn.
fn serpents(painter: &mut Painter) {
    let gold_top = color(0xf0c674, 1.0);
    let gold_bottom = color(0xc69641, 1.0);
    let outline = color(0, 0.7);
    let beasts = [serpent(false), serpent(true)];
    for beast in &beasts {
        for part in [&beast.body, &beast.head, &beast.lappet] {
            let mut closed = part.clone();
            closed.push(part[0]);
            painter.stroke(&[&closed], 0.9, (0.0, 0.0), outline);
        }
    }
    for beast in &beasts {
        for part in [&beast.body, &beast.head, &beast.lappet] {
            painter.fill_shaded(part, gold_top, gold_bottom);
        }
        painter.fill(&[&beast.eye], color(0x17130f, 1.0));
    }
}

struct Serpent {
    body: Vec<(f32, f32)>,
    head: Vec<(f32, f32)>,
    lappet: Vec<(f32, f32)>,
    eye: Vec<(f32, f32)>,
}

fn serpent(turned: bool) -> Serpent {
    let place = |x: f32, y: f32| if turned { (W - x, H - y) } else { (x, y) };
    let (inset, radius, tip, k) = (4.0, H / 2.0, W - 46.0, 1.15);
    let (mut left, mut right) = (Vec::new(), Vec::new());
    let mut rib = |x: f32, y: f32, nx: f32, ny: f32, width: f32| {
        left.push(place(x + nx * width / 2.0, y + ny * width / 2.0));
        right.push(place(x - nx * width / 2.0, y - ny * width / 2.0));
    };
    // The tail and the back, along the top edge.
    let mut x = tip;
    while x > radius {
        let s = tip - x;
        let width = if s < 34.0 {
            lerp(0.5, 1.6, smooth(s / 34.0))
        } else {
            1.6
        };
        let lift = if s < 20.0 {
            (1.0 - s / 20.0).powi(2) * 3.0
        } else {
            0.0
        };
        rib(x, inset + width / 2.0 + lift, 0.0, -1.0, width);
        x -= 3.0;
    }
    // The neck, thickening round the end.
    for i in 0..=40 {
        let a = i as f32 / 40.0;
        let angle = -FRAC_PI_2 - a * PI;
        let width = lerp(1.6, 5.0 * k, smooth(a));
        let r = radius - inset - width / 2.0;
        rib(
            radius + r * angle.cos(),
            radius + r * angle.sin(),
            angle.cos(),
            angle.sin(),
            width,
        );
    }
    let mut body = left;
    body.extend(right.into_iter().rev());

    // The head in profile: u along the snout, v up from the jaw's line.
    let at = |u: f32, v: f32| place(radius + u * k, H - inset - v * k);
    let mut head = Outline::new(at(-0.5, 0.0));
    head.line(at(8.0, 0.0));
    head.quad(at(13.0, 0.1), at(17.6, 1.5));
    head.line(at(17.2, 2.3));
    head.quad(at(13.0, 2.1), at(9.6, 3.2));
    head.quad(at(14.5, 3.9), at(20.6, 3.6));
    head.cubic(at(23.3, 3.8), at(24.8, 6.2), at(23.3, 8.2));
    head.cubic(at(22.3, 9.6), at(20.2, 9.4), at(19.8, 7.9));
    head.cubic(at(21.2, 8.2), at(22.2, 7.2), at(21.4, 6.2));
    head.cubic(at(20.6, 5.4), at(19.0, 5.6), at(17.0, 6.2));
    head.quad(at(12.5, 7.4), at(9.0, 9.2));
    head.cubic(at(6.5, 10.3), at(2.6, 9.8), at(0.6, 7.4));
    head.line(at(-0.5, 5.0));

    // The neck lappet, a tapering tendril from the back of the skull.
    let tendril: [(f32, f32, f32); 6] = [
        (2.6, 9.3, 1.5),
        (0.4, 10.2, 1.4),
        (-2.6, 10.3, 1.2),
        (-5.2, 9.6, 1.0),
        (-6.5, 8.2, 0.8),
        (-5.5, 7.0, 0.5),
    ];
    let (mut upper, mut lower) = (Vec::new(), Vec::new());
    for (i, &(u, v, width)) in tendril.iter().enumerate() {
        let next = tendril[(i + 1).min(tendril.len() - 1)];
        let previous = tendril[i.saturating_sub(1)];
        let (du, dv) = (next.0 - previous.0, next.1 - previous.1);
        let length = du.hypot(dv);
        upper.push(at(
            u - dv / length * width / 2.0,
            v + du / length * width / 2.0,
        ));
        lower.push(at(
            u + dv / length * width / 2.0,
            v - du / length * width / 2.0,
        ));
    }
    let mut lappet = upper;
    lappet.extend(lower.into_iter().rev());

    let mut eye = Outline::new(at(3.1, 6.1));
    eye.quad(at(6.4, 10.0), at(11.8, 6.6));
    eye.quad(at(7.0, 3.6), at(3.1, 6.1));

    Serpent {
        body,
        head: head.points,
        lappet,
        eye: eye.points,
    }
}

/// A closed outline with its curves flattened into short lines.
struct Outline {
    points: Vec<(f32, f32)>,
}

const CURVE_STEPS: usize = 8;

impl Outline {
    fn new(start: (f32, f32)) -> Self {
        Self {
            points: vec![start],
        }
    }

    fn last(&self) -> (f32, f32) {
        *self.points.last().expect("an outline starts with a point")
    }

    fn line(&mut self, to: (f32, f32)) {
        self.points.push(to);
    }

    fn quad(&mut self, control: (f32, f32), to: (f32, f32)) {
        let from = self.last();
        for step in 1..=CURVE_STEPS {
            let t = step as f32 / CURVE_STEPS as f32;
            let u = 1.0 - t;
            self.points.push((
                u * u * from.0 + 2.0 * u * t * control.0 + t * t * to.0,
                u * u * from.1 + 2.0 * u * t * control.1 + t * t * to.1,
            ));
        }
    }

    fn cubic(&mut self, first: (f32, f32), second: (f32, f32), to: (f32, f32)) {
        let from = self.last();
        for step in 1..=CURVE_STEPS {
            let t = step as f32 / CURVE_STEPS as f32;
            let u = 1.0 - t;
            let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            self.points.push((
                a * from.0 + b * first.0 + c * second.0 + d * to.0,
                a * from.1 + b * first.1 + c * second.1 + d * to.1,
            ));
        }
    }
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// A domed rivet at each end of the iron plate.
fn rivets(painter: &mut Painter) {
    for x in [14.5, W - 14.5] {
        painter.circle(x + 0.4, MIDDLE + 0.7, 4.4, color(0, 0.65));
        painter.circle(x, MIDDLE, 3.6, color(0xb98a39, 1.0));
        painter.circle(x - 0.5, MIDDLE - 0.6, 2.7, color(0xe6ba60, 1.0));
        painter.circle(x - 1.2, MIDDLE - 1.3, 1.1, color(0xfff7db, 0.92));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_recording_bars_end_where_the_carved_row_would_not_reach() {
        let style = crate::theme::Style::of(crate::theme::Theme::Runepinne, Default::default());
        let layout = Layout::of(&style);
        let last_live = layout.live_bar(0.0) + style.bar_width;
        assert!(
            last_live < layout.right - 40.0,
            "room is left for «slipp ⌘»"
        );
        let last_slot = layout.slot(LIVE_BARS - 1) + RUNE_WIDTH;
        assert!(
            last_slot < layout.right - 50.0,
            "room is left for «rister …»"
        );
    }

    #[test]
    fn the_take_that_waits_leaves_room_for_the_words_in_every_theme() {
        use crate::theme::{Accent, Desktop, Theme};
        let omarchy = Theme::Omarchy(Desktop {
            theme: crate::theme::tests::tokyo_night(),
            rounding: 0,
        });
        // The widest letters are Omarchy's monospace ones, 0.6 em each; the others take less than 0.5 em in
        // these words.
        for (theme, letter) in [
            (Theme::Runepinne, 0.5),
            (Theme::SmiddJern, 0.5),
            (Theme::Rund, 0.5),
            (Theme::Windows(Accent::default()), 0.5),
            (Theme::MacOs(Accent::MACOS_BLUE), 0.5),
            (omarchy, 0.6),
        ] {
            let style = crate::theme::Style::of(theme, false);
            let layout = Layout::of(&style);
            let last = layout.slot_bar(LIVE_BARS - 1, style.bar_width, 1.0) + style.bar_width;
            for say in [Language::Bokmal, Language::Nynorsk] {
                let width = loading_model(say).chars().count() as f32 * style.size * letter;
                assert!(
                    last + HINT_GAP <= layout.right - width,
                    "{theme:?}: the bars end at {last}, the words start at {}",
                    layout.right - width
                );
            }
        }
    }

    #[test]
    fn systems_box_on_omarchy_leaves_room_for_the_hint_and_rister() {
        let style = crate::theme::Style::of(
            crate::theme::Theme::Omarchy(crate::theme::Desktop {
                theme: crate::theme::tests::tokyo_night(),
                rounding: 0,
            }),
            false,
        );
        let layout = Layout::of(&style);
        // A monospace letter is 0.6 em.
        let letters = |text: &str| text.chars().count() as f32 * style.size * 0.6;
        let last_live = layout.live_bar(0.0) + style.bar_width;
        assert!(
            last_live + HINT_GAP <= layout.right - letters("slipp Super"),
            "«slipp Super» stands clear of the bars"
        );
        let last_slot = layout.slot(LIVE_BARS) + 2.0;
        assert!(
            last_slot < layout.right - letters("rister …"),
            "the cursor's last step stays clear of «rister …»"
        );
        assert!(
            layout.time + 4.0 * style.digit < layout.bars,
            "the time stands clear of the bars"
        );
    }

    #[test]
    fn systems_flyout_on_windows_leaves_room_for_the_key_cap_and_rister() {
        let style = crate::theme::Style::of(
            crate::theme::Theme::Windows(crate::theme::Accent::default()),
            false,
        );
        let layout = Layout::of(&style);
        let caps = style.keycaps.expect("key caps");
        // Segoe UI's letters take at most 0.6 em; «slipp» and a cap with «Ctrl» in it.
        let letters = |text: &str, size: f32| text.chars().count() as f32 * size * 0.6;
        let hint = letters("slipp", style.size)
            + KEYCAP_WORD_GAP
            + letters("Ctrl", style.size - 1.0)
            + 2.0 * caps.pad;
        let last_live = layout.live_bar(0.0) + style.bar_width;
        assert!(
            last_live + HINT_GAP <= layout.right - hint,
            "«slipp [Ctrl]» stands clear of the bars"
        );
        let last_slot = layout.slot(LIVE_BARS) + 2.0;
        assert!(last_slot < layout.right - letters("rister …", style.size));
        assert!(
            layout.time + 3.0 * style.digit + style.colon < layout.bars,
            "the time stands clear of the bars"
        );
        assert!(caps.height < H - 20.0, "the cap sits inside the pill");
    }

    #[test]
    fn systems_glass_on_macos_leaves_room_for_the_key_caps_and_rister() {
        let style = crate::theme::Style::of(
            crate::theme::Theme::MacOs(crate::theme::Accent::MACOS_BLUE),
            true,
        );
        let layout = Layout::of(&style);
        let caps = style.keycaps.expect("key caps");
        assert!(caps.edge.is_none(), "macOS's caps are only filled");
        // SF Pro's letters take at most 0.46 em in these words (Core Text); 0.5 leaves room to spare.
        let letters = |text: &str, size: f32| text.chars().count() as f32 * size * 0.5;
        let last_live = layout.live_bar(0.0) + style.bar_width;
        // «slipp [⌘]», and the hands-free «[⌃⌘X] stopper».
        let let_go = letters("slipp", style.size) + KEYCAP_WORD_GAP + COMMAND_SLOT + 2.0 * caps.pad;
        let chord = CONTROL_SLOT
            + CHORD_GAP
            + COMMAND_SLOT
            + CHORD_GAP
            + letters("X", style.size - 1.0)
            + 2.0 * caps.pad;
        assert!(
            last_live + HINT_GAP <= layout.right - let_go,
            "«slipp [⌘]» stands clear of the bars"
        );
        // The hands-free hint is wider; the newest bars give way to it, and it stays clear of the time.
        let stops = chord + KEYCAP_WORD_GAP + letters("stopper", style.size);
        assert!(layout.bars + HINT_GAP <= layout.right - stops);
        let last_slot = layout.slot(LIVE_BARS) + 2.0;
        assert!(last_slot < layout.right - letters("rister …", style.size));
        assert!(caps.height < H - 20.0, "the cap sits inside the pill");
        // The ⌘ drawn reaches 6 pt either side of its middle; the cap holds it with room to spare.
        assert!(COMMAND_SLOT + 2.0 * caps.pad >= 12.0 + 2.0 * 3.0);
    }

    #[test]
    fn the_key_caps_name_the_key_to_let_go_of_or_the_chord_that_stops() {
        assert_eq!(
            keycap_pieces(false, HeldKey::Named("Ctrl"), Language::Bokmal),
            vec![Piece::Word("slipp"), Piece::Key("Ctrl")]
        );
        assert_eq!(
            keycap_pieces(false, HeldKey::Command, Language::Bokmal),
            vec![Piece::Word("slipp"), Piece::Drawn(Drawn::Command)],
            "⌘ is drawn in its cap"
        );
        let chord: Vec<Piece> = if cfg!(target_os = "macos") {
            vec![Piece::Drawn(Drawn::StopChord), Piece::Word("stoppar")]
        } else {
            HANDS_FREE_KEYS
                .split('+')
                .map(Piece::Key)
                .chain([Piece::Word("stoppar")])
                .collect()
        };
        assert_eq!(
            keycap_pieces(true, HeldKey::Named("Ctrl"), Language::Nynorsk),
            chord
        );
        let expected = if cfg!(target_os = "macos") {
            "one cap with ⌃⌘X and the word"
        } else {
            "three keys and the word"
        };
        assert_eq!(
            chord.len(),
            if cfg!(target_os = "macos") { 2 } else { 4 },
            "{expected}"
        );
    }

    #[test]
    fn a_block_bar_takes_one_of_eight_heights_and_the_highest_is_whole() {
        assert_eq!(block_height(LOWEST_BAR), HIGHEST_BAR / 8.0);
        assert_eq!(block_height(HIGHEST_BAR), HIGHEST_BAR);
        assert_eq!(block_height(0.0), HIGHEST_BAR / 8.0);
        let heights: std::collections::BTreeSet<u32> = (0..=200)
            .map(|step| block_height(LOWEST_BAR + step as f32 * 0.105) as u32)
            .collect();
        assert_eq!(heights.len(), 8);
    }

    #[test]
    fn the_hint_draws_command_and_names_every_other_key_in_words_whatever_the_system() {
        assert!(keys_drawn(false, HeldKey::Command));
        assert!(!keys_drawn(false, HeldKey::Named("Ctrl")));
        for key in [HeldKey::Command, HeldKey::Named("F13")] {
            assert_eq!(keys_drawn(true, key), cfg!(target_os = "macos"), "{key:?}");
        }
    }

    #[test]
    fn the_held_key_is_the_configured_one_or_the_systems_own() {
        let mac = cfg!(target_os = "macos");
        let command = if mac {
            HeldKey::Command
        } else if cfg!(windows) {
            HeldKey::Named("Win")
        } else {
            HeldKey::Named("Super")
        };
        assert_eq!(HeldKey::of(&HoldKey::RightCommand), command);
        assert_eq!(HeldKey::of(&HoldKey::LeftCommand), command);
        assert_eq!(HeldKey::of(&HoldKey::RightControl), HeldKey::Named("Ctrl"));
        assert_eq!(HeldKey::of(&HoldKey::LeftShift), HeldKey::Named("Shift"));
        assert_eq!(
            HeldKey::of(&HoldKey::RightOption),
            HeldKey::Named(if mac { "Option" } else { "Alt Gr" })
        );
        assert_eq!(
            HeldKey::of(&HoldKey::LeftOption),
            HeldKey::Named(if mac { "Option" } else { "Alt" })
        );
        assert_eq!(HeldKey::of(&HoldKey::Fn), HeldKey::Named("fn"));
        assert_eq!(HeldKey::of(&HoldKey::Function(1)), HeldKey::Named("F1"));
        assert_eq!(HeldKey::of(&HoldKey::Function(19)), HeldKey::Named("F19"));
        let own = HeldKey::of(&HoldKey::default());
        assert_eq!(HeldKey::of(&HoldKey::Unknown("right-hyper".into())), own);
        assert_eq!(HeldKey::of(&HoldKey::Function(20)), own);
    }

    #[test]
    fn a_serpent_stays_on_the_plate() {
        for turned in [false, true] {
            let serpent = serpent(turned);
            for &(x, y) in serpent
                .body
                .iter()
                .chain(&serpent.head)
                .chain(&serpent.lappet)
            {
                assert!(
                    (0.0..=W).contains(&x) && (0.0..=H).contains(&y),
                    "({x}, {y})"
                );
            }
        }
    }

    #[test]
    fn the_second_serpent_is_the_first_turned() {
        let (first, second) = (serpent(false), serpent(true));
        for (a, b) in first.head.iter().zip(&second.head) {
            assert!((a.0 + b.0 - W).abs() < 1e-3 && (a.1 + b.1 - H).abs() < 1e-3);
        }
    }

    #[test]
    fn each_message_reads_as_design_md_gives_it() {
        let read = |look: Look| {
            let message = Message::of(&look, Language::Bokmal).expect("words alone");
            (
                format!("{}{}", message.first, message.rest),
                message.first_fixed,
            )
        };
        assert_eq!(
            read(Look::HeardNothing {
                microphone: "Shure MV7"
            }),
            ("Hørte ingenting · lyttet på Shure MV7".to_owned(), true)
        );
        assert_eq!(
            read(Look::MicrophoneChanged {
                microphone: "Shure MV7"
            }),
            ("Shure MV7 · koblet til, brukes nå".to_owned(), false)
        );
        assert_eq!(
            read(Look::NotInserted),
            ("Ikke satt inn · ligger i Siste tekster".to_owned(), true)
        );
        assert_eq!(
            read(Look::AdministratorWindow),
            (
                "Administratorvindu · ligger i Siste tekster".to_owned(),
                true
            )
        );
        assert_eq!(
            read(Look::TranscriptionFailed),
            ("Transkriberingen feilet".to_owned(), true)
        );
        assert_eq!(
            read(Look::NoMicrophone),
            ("Ingen mikrofon er koblet til".to_owned(), true)
        );
        assert_eq!(
            read(Look::MicrophoneNotOpened {
                microphone: "Shure MV7"
            }),
            ("Shure MV7 · kunne ikke åpnes".to_owned(), false)
        );
    }

    #[test]
    fn in_nynorsk_each_message_is_nynorsk_with_the_microphone_set_in() {
        let read = |look: Look| {
            let message = Message::of(&look, Language::Nynorsk).expect("words alone");
            (
                format!("{}{}", message.first, message.rest),
                message.first_fixed,
            )
        };
        let microphone = "Shure MV7";
        assert_eq!(
            read(Look::HeardNothing { microphone }),
            ("Høyrde ingenting · lytta på Shure MV7".to_owned(), true)
        );
        assert_eq!(
            read(Look::MicrophoneChanged { microphone }),
            ("Shure MV7 · kopla til, blir brukt no".to_owned(), false)
        );
        assert_eq!(
            read(Look::NotInserted),
            ("Ikkje sett inn · ligg i Siste tekstar".to_owned(), true)
        );
        assert_eq!(
            read(Look::AdministratorWindow),
            (
                "Administratorvindauge · ligg i Siste tekstar".to_owned(),
                true
            )
        );
        assert_eq!(
            read(Look::TranscriptionFailed),
            ("Transkriberinga feila".to_owned(), true)
        );
        assert_eq!(
            read(Look::NoMicrophone),
            ("Ingen mikrofon er kopla til".to_owned(), true)
        );
        assert_eq!(
            read(Look::MicrophoneNotOpened { microphone }),
            ("Shure MV7 · kunne ikkje opnast".to_owned(), false)
        );
    }

    #[test]
    fn the_hint_lets_go_and_stops_in_the_language_chosen() {
        assert_eq!(
            (let_go(Language::Bokmal), stops(Language::Bokmal)),
            ("slipp", "stopper")
        );
        assert_eq!(
            (let_go(Language::Nynorsk), stops(Language::Nynorsk)),
            ("slepp", "stoppar")
        );
    }

    #[test]
    fn every_message_fits_the_pill_in_every_theme() {
        // Measured with Core Text, these words take at most 0.46 em a letter in Alegreya Sans Medium and
        // SF Pro (204 pt of the 376 pt there is); 0.6 leaves a third more for a wider system font, such as
        // Segoe UI in System on Windows. The Viking themes draw in the Alegreya Sans Skald ships, where
        // the longest, nynorsk's «Administratorvindauge · ligg i Siste tekstar», takes 239 pt, 0.37 em a
        // letter, so 0.5 is margin enough there. System on Omarchy sets them in a monospace font, which
        // gives every letter 0.6 em.
        let omarchy = crate::theme::Theme::Omarchy(crate::theme::Desktop {
            theme: crate::theme::tests::tokyo_night(),
            rounding: 0,
        });
        for theme in [
            crate::theme::Theme::Runepinne,
            crate::theme::Theme::SmiddJern,
            crate::theme::Theme::Rund,
            omarchy,
            crate::theme::Theme::Windows(crate::theme::Accent::default()),
            crate::theme::Theme::MacOs(crate::theme::Accent::MACOS_BLUE),
        ] {
            let style = crate::theme::Style::of(theme, false);
            let icon = style
                .message_icon
                .map_or(0.0, |_| MESSAGE_ICON + MESSAGE_ICON_GAP);
            let room = W - 2.0 * style.pad - icon;
            let em_a_letter = if style.family == crate::theme::ALEGREYA_SANS {
                0.5
            } else {
                0.6
            };
            for look in [
                Look::NotInserted,
                Look::AdministratorWindow,
                Look::TranscriptionFailed,
                Look::NoMicrophone,
            ] {
                for say in [Language::Bokmal, Language::Nynorsk] {
                    let message = Message::of(&look, say).unwrap();
                    let letters =
                        (message.first.chars().count() + message.rest.chars().count()) as f32;
                    assert!(
                        letters * style.size * em_a_letter < room,
                        "{look:?} in {theme:?}, {say:?}"
                    );
                }
            }
        }
    }
}
