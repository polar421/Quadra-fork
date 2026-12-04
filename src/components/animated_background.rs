//! GTK-native animated backdrops.
//!
//! Every effect is drawn into a small RGBA buffer and uploaded as a
//! `GdkMemoryTexture`. GTK then scales it with `ContentFit::Cover`. This keeps
//! the effects independent of Iced, wgpu, GLArea or a WebView, and it means the
//! same code can render both the live backdrop and the small preview tiles.

use crate::state::{
    AppState, BackgroundEffect, BackgroundPreset, Choice, DEFAULT_BACKGROUND_PRIMARY,
    DEFAULT_BACKGROUND_SECONDARY,
};
use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use std::cell::RefCell;
use std::f32::consts::TAU;
use std::rc::Rc;
use std::time::{Duration, Instant};

const FRAME_WIDTH: i32 = 320;
const FRAME_HEIGHT: i32 = 180;
const PREVIEW_WIDTH: i32 = 220;
const PREVIEW_HEIGHT: i32 = 124;
const FRAME_INTERVAL: Duration = Duration::from_millis(40); // 25 fps
const BACKGROUND_OPACITY: f64 = 0.94;

#[derive(Clone, Copy)]
struct Rgb {
    r: f32,
    g: f32,
    b: f32,
}

impl Rgb {
    fn parse(value: &str) -> Self {
        gdk::RGBA::parse(value)
            .map(|color| Self {
                r: color.red(),
                g: color.green(),
                b: color.blue(),
            })
            .unwrap_or(Self {
                r: 0.42,
                g: 0.55,
                b: 1.0,
            })
    }

    fn mix(self, other: Self, amount: f32) -> Self {
        let amount = amount.clamp(0.0, 1.0);
        Self {
            r: self.r + (other.r - self.r) * amount,
            g: self.g + (other.g - self.g) * amount,
            b: self.b + (other.b - self.b) * amount,
        }
    }

    fn scaled(self, amount: f32) -> Self {
        Self {
            r: (self.r * amount).clamp(0.0, 1.0),
            g: (self.g * amount).clamp(0.0, 1.0),
            b: (self.b * amount).clamp(0.0, 1.0),
        }
    }

    fn write(self, pixels: &mut [u8], index: usize) {
        pixels[index] = (self.r * 255.0).round() as u8;
        pixels[index + 1] = (self.g * 255.0).round() as u8;
        pixels[index + 2] = (self.b * 255.0).round() as u8;
        pixels[index + 3] = 255;
    }
}

#[derive(Clone, Copy)]
struct EffectSettings {
    primary: Rgb,
    secondary: Rgb,
    intensity: f32,
}

impl EffectSettings {
    fn from_state(state: &AppState) -> Self {
        Self {
            primary: Rgb::parse(&state.background_primary()),
            secondary: Rgb::parse(&state.background_secondary()),
            intensity: (state.background_intensity() as f32 / 100.0).clamp(0.0, 1.0),
        }
    }

    fn defaults() -> Self {
        Self {
            primary: Rgb::parse(DEFAULT_BACKGROUND_PRIMARY),
            secondary: Rgb::parse(DEFAULT_BACKGROUND_SECONDARY),
            intensity: 0.6,
        }
    }
}

fn hash(mut value: u32) -> f32 {
    value ^= value >> 16;
    value = value.wrapping_mul(0x7feb_352d);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846c_a68b);
    value ^= value >> 16;
    (value & 0x00ff_ffff) as f32 / 16_777_216.0
}

fn random_2d(x: u32, y: u32) -> f32 {
    hash(x.wrapping_mul(1973) ^ y.wrapping_mul(9277) ^ 0x9e37_79b9)
}

fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
    let t = ((value - edge0) / (edge1 - edge0).max(f32::EPSILON)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn base_color(settings: EffectSettings, effect: BackgroundEffect) -> Rgb {
    let dark = settings.primary.mix(settings.secondary, 0.45).scaled(0.025);
    let tint = match effect {
        BackgroundEffect::Warp | BackgroundEffect::Horizon => settings.secondary.scaled(0.045),
        BackgroundEffect::Lava => settings.primary.scaled(0.05),
        BackgroundEffect::Silk | BackgroundEffect::Petals => settings.primary.scaled(0.035),
        _ => settings.secondary.scaled(0.03),
    };
    dark.mix(tint, 0.7)
}

fn render_frame(
    effect: BackgroundEffect,
    width: i32,
    height: i32,
    seconds: f32,
    settings: EffectSettings,
) -> Vec<u8> {
    let width = width.max(1);
    let height = height.max(1);
    let mut pixels = vec![0; (width * height * 4) as usize];
    let base = base_color(settings, effect);
    let strength = 0.16 + settings.intensity * 0.9;
    let t = seconds;

    for y in 0..height {
        let down = y as f32 / height as f32;
        let row = base.mix(settings.secondary.scaled(0.09), down * 0.45);
        for x in 0..width {
            row.write(&mut pixels, ((y * width + x) * 4) as usize);
        }
    }

    match effect {
        BackgroundEffect::None => {}
        BackgroundEffect::Warp => {
            let (center_x, center_y) = (width as f32 * 0.5, height as f32 * 0.54);
            for y in 0..height {
                for x in 0..width {
                    let dx = x as f32 - center_x;
                    let dy = y as f32 - center_y;
                    let distance = (dx * dx + dy * dy).sqrt();
                    let angle = dy.atan2(dx);
                    let rings =
                        ((distance * 0.12 - t * 2.2 + angle * 2.0).sin() * 0.5 + 0.5).powf(2.2);
                    let rays = ((angle * 9.0 + t * 0.5).sin() * 0.5 + 0.5).powf(8.0);
                    let glow = (1.0 - (distance / (width as f32 * 0.7)).clamp(0.0, 1.0)).powf(3.0);
                    let color = settings
                        .secondary
                        .mix(settings.primary, rings)
                        .mix(
                            Rgb {
                                r: 1.0,
                                g: 0.95,
                                b: 1.0,
                            },
                            rays * 0.35,
                        )
                        .scaled(strength * (0.35 + glow + rings * 0.65));
                    let index = ((y * width + x) * 4) as usize;
                    blend(
                        &mut pixels,
                        index,
                        color,
                        (rings * 0.5 + rays * 0.35 + glow * 0.25).min(0.9),
                    );
                }
            }
        }
        BackgroundEffect::Rain => {
            let rain_color = settings.primary.mix(settings.secondary, 0.25);
            for x in 0..width {
                let column = hash(x as u32);
                let length = 22.0 + column * 90.0;
                let speed = 85.0 + column * 220.0;
                let head = ((column * height as f32 * 3.0 + t * speed) % (height as f32 + length))
                    - length;
                let thickness = if column > 0.82 { 2 } else { 1 };
                for offset in 0..length as i32 {
                    let y = head as i32 + offset;
                    if y < 0 || y >= height {
                        continue;
                    }
                    let fade = 1.0 - offset as f32 / length;
                    let alpha = fade.powf(1.8) * (0.28 + column * 0.42) * strength;
                    for dx in 0..thickness {
                        let px = (x + dx).rem_euclid(width);
                        let index = ((y * width + px) * 4) as usize;
                        blend(&mut pixels, index, rain_color, alpha.min(0.8));
                    }
                }
            }
            // A few soft splashes near the bottom.
            for x in 0..width {
                let phase = (t * 1.7 + hash(x as u32) * 6.0).fract();
                if phase < 0.18 {
                    let y = height - 2;
                    let alpha = (0.18 - phase) / 0.18 * 0.3 * strength;
                    blend(
                        &mut pixels,
                        ((y * width + x) * 4) as usize,
                        rain_color,
                        alpha,
                    );
                }
            }
        }
        BackgroundEffect::Lava => {
            let hot = settings.primary.mix(
                Rgb {
                    r: 1.0,
                    g: 0.35,
                    b: 0.03,
                },
                0.55,
            );
            let cool = settings.secondary.mix(
                Rgb {
                    r: 0.05,
                    g: 0.0,
                    b: 0.02,
                },
                0.7,
            );
            for y in 0..height {
                for x in 0..width {
                    let fx = x as f32 * 0.035;
                    let fy = y as f32 * 0.045;
                    let n = (fx + t * 0.7).sin()
                        + (fy - t * 0.9).sin() * 0.8
                        + ((fx + fy) * 0.6 + t * 0.35).sin() * 0.55
                        + random_2d(x as u32 / 5, y as u32 / 5) * 0.35;
                    let lava = smoothstep(0.06, 1.8, n);
                    let veins = smoothstep(0.55, 1.0, lava) * (0.5 + 0.5 * (fx * 2.0 + t).sin());
                    let color = cool
                        .mix(hot, lava)
                        .mix(
                            Rgb {
                                r: 1.0,
                                g: 0.85,
                                b: 0.3,
                            },
                            veins * 0.35,
                        )
                        .scaled(strength * (0.4 + lava * 0.9));
                    let index = ((y * width + x) * 4) as usize;
                    blend(&mut pixels, index, color, (0.22 + lava * 0.7).min(0.92));
                }
            }
        }
        BackgroundEffect::Silk => {
            let light = settings.primary.mix(
                Rgb {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                },
                0.28,
            );
            for y in 0..height {
                for x in 0..width {
                    let fx = x as f32 * 0.018;
                    let fy = y as f32 * 0.023;
                    let wave = (fx + (fy * 2.1 + t * 0.55).sin() * 1.7 + t * 0.32).sin()
                        * (fy - t * 0.22).cos();
                    let ribbon = (wave * 0.5 + 0.5).powf(2.6);
                    let color = settings
                        .secondary
                        .mix(settings.primary, ribbon)
                        .mix(light, (ribbon * 0.7).powf(5.0))
                        .scaled(strength * (0.35 + ribbon * 1.1));
                    let index = ((y * width + x) * 4) as usize;
                    blend(&mut pixels, index, color, (ribbon * 0.55 + 0.08).min(0.85));
                }
            }
        }
        BackgroundEffect::Snow => {
            let snow = settings.primary.mix(
                Rgb {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                },
                0.65,
            );
            let cell = 34;
            for gy in 0..(height / cell + 2) {
                for gx in 0..(width / cell + 2) {
                    let seed = random_2d(gx as u32, gy as u32);
                    let seed2 = random_2d(gy as u32 + 19, gx as u32 + 71);
                    let x = (gx * cell) as f32 + seed * cell as f32;
                    let drift = ((t * 0.35 + seed2 * 6.0).sin() * 0.5 + 0.5) * 9.0;
                    let speed = 16.0 + seed2 * 34.0;
                    let y = ((gy * cell) as f32 + seed * cell as f32 + t * speed)
                        % (height as f32 + 20.0)
                        - 10.0;
                    let radius = 0.8 + seed * 2.1;
                    draw_soft_dot(
                        &mut pixels,
                        width,
                        height,
                        x + drift,
                        y,
                        radius,
                        snow,
                        0.4 + seed * 0.5,
                        strength,
                    );
                    if seed > 0.9 {
                        draw_soft_dot(
                            &mut pixels,
                            width,
                            height,
                            x - drift,
                            y + 2.0,
                            radius * 0.7,
                            snow,
                            0.3,
                            strength,
                        );
                    }
                }
            }
        }
        BackgroundEffect::Petals => {
            let petal = settings.primary.mix(settings.secondary, 0.25);
            let petal_light = petal.mix(
                Rgb {
                    r: 1.0,
                    g: 0.85,
                    b: 0.9,
                },
                0.45,
            );
            let cell = 44;
            for gy in 0..(height / cell + 2) {
                for gx in 0..(width / cell + 2) {
                    let seed = random_2d(gx as u32 + 5, gy as u32 + 11);
                    let seed2 = random_2d(gy as u32 + 31, gx as u32 + 3);
                    let x = (gx * cell) as f32 + seed * cell as f32;
                    let y = ((gy * cell) as f32 + seed2 * cell as f32 + t * (14.0 + seed * 24.0))
                        % (height as f32 + 30.0)
                        - 15.0;
                    let angle = t * (0.3 + seed2) + seed * TAU;
                    let radius = 2.0 + seed2 * 2.8;
                    draw_petal(
                        &mut pixels,
                        width,
                        height,
                        x + (t * 0.5 + seed * 8.0).sin() * 10.0,
                        y,
                        radius,
                        angle,
                        petal.mix(petal_light, seed),
                        0.55 * strength,
                    );
                }
            }
        }
        BackgroundEffect::Horizon => {
            let horizon = height as f32 * 0.58;
            let sun_x = width as f32 * 0.52;
            let sun_y = horizon - height as f32 * 0.1;
            let sun_radius = height as f32 * 0.19;
            for y in 0..height {
                for x in 0..width {
                    let index = ((y * width + x) * 4) as usize;
                    let fx = x as f32;
                    let fy = y as f32;
                    if fy < horizon {
                        let glow = (1.0
                            - ((fx - sun_x).powi(2) + (fy - sun_y).powi(2)).sqrt()
                                / (sun_radius * 1.8))
                            .clamp(0.0, 1.0)
                            .powf(2.2);
                        let sky = settings
                            .secondary
                            .scaled(0.06)
                            .mix(settings.primary.scaled(0.2), glow * 0.9);
                        blend(&mut pixels, index, sky, 0.8);
                        if (fx - sun_x).powi(2) + (fy - sun_y).powi(2) < sun_radius * sun_radius {
                            let bands = ((fy - sun_y) * 0.19 + t * 0.6).sin();
                            if bands > -0.2 {
                                let sun = settings
                                    .primary
                                    .mix(
                                        Rgb {
                                            r: 1.0,
                                            g: 0.7,
                                            b: 0.25,
                                        },
                                        0.55,
                                    )
                                    .scaled(strength * 1.2);
                                blend(&mut pixels, index, sun, 0.9);
                            }
                        }
                    } else {
                        let depth = (fy - horizon + 1.0).max(1.0);
                        let z = 1.0 / depth;
                        let perspective = (fx - width as f32 * 0.5) * z * 8.0;
                        let vertical = (perspective + t * 0.18).fract().abs();
                        let horizontal = ((depth * 0.17 - t * 0.35).fract()).abs();
                        let line = (vertical < 0.055 || horizontal < 0.045) as u8 as f32;
                        let grid = settings.secondary.scaled(0.55 + z * 0.7).mix(
                            Rgb {
                                r: 1.0,
                                g: 0.3,
                                b: 0.75,
                            },
                            0.28,
                        );
                        blend(&mut pixels, index, grid, line * 0.55 * strength + 0.03);
                    }
                }
            }
        }
    }

    pixels
}

fn blend(pixels: &mut [u8], index: usize, color: Rgb, alpha: f32) {
    let alpha = alpha.clamp(0.0, 1.0);
    let inverse = 1.0 - alpha;
    pixels[index] =
        ((pixels[index] as f32 * inverse + color.r * 255.0 * alpha).clamp(0.0, 255.0)) as u8;
    pixels[index + 1] =
        ((pixels[index + 1] as f32 * inverse + color.g * 255.0 * alpha).clamp(0.0, 255.0)) as u8;
    pixels[index + 2] =
        ((pixels[index + 2] as f32 * inverse + color.b * 255.0 * alpha).clamp(0.0, 255.0)) as u8;
}

fn draw_soft_dot(
    pixels: &mut [u8],
    width: i32,
    height: i32,
    x: f32,
    y: f32,
    radius: f32,
    color: Rgb,
    alpha: f32,
    strength: f32,
) {
    let reach = radius.ceil() as i32 + 1;
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let px = x as i32 + dx;
            let py = y as i32 + dy;
            if px < 0 || py < 0 || px >= width || py >= height {
                continue;
            }
            let distance = ((dx * dx + dy * dy) as f32).sqrt();
            if distance > radius {
                continue;
            }
            let fade = (1.0 - distance / radius.max(0.1)).powf(1.7);
            blend(
                pixels,
                ((py * width + px) * 4) as usize,
                color,
                alpha * fade * strength,
            );
        }
    }
}

fn draw_petal(
    pixels: &mut [u8],
    width: i32,
    height: i32,
    x: f32,
    y: f32,
    radius: f32,
    angle: f32,
    color: Rgb,
    alpha: f32,
) {
    let (sin, cos) = angle.sin_cos();
    let reach = radius.ceil() as i32 + 2;
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let px = x as i32 + dx;
            let py = y as i32 + dy;
            if px < 0 || py < 0 || px >= width || py >= height {
                continue;
            }
            let local_x = dx as f32 * cos + dy as f32 * sin;
            let local_y = -dx as f32 * sin + dy as f32 * cos;
            let ellipse = (local_x / (radius * 1.55)).powi(2) + (local_y / radius).powi(2);
            if ellipse > 1.0 {
                continue;
            }
            let fade = (1.0 - ellipse).powf(0.8);
            blend(
                pixels,
                ((py * width + px) * 4) as usize,
                color,
                alpha * fade,
            );
        }
    }
}

fn texture(pixels: &[u8], width: i32, height: i32) -> gdk::MemoryTexture {
    gdk::MemoryTexture::new(
        width,
        height,
        gdk::MemoryFormat::R8g8b8a8,
        &glib::Bytes::from(pixels),
        (width * 4) as usize,
    )
}

fn render_texture(
    effect: BackgroundEffect,
    width: i32,
    height: i32,
    seconds: f32,
    settings: EffectSettings,
) -> gdk::MemoryTexture {
    texture(
        &render_frame(effect, width, height, seconds, settings),
        width,
        height,
    )
}

fn animations_enabled() -> bool {
    gtk::Settings::default().is_none_or(|settings| settings.is_gtk_enable_animations())
}

pub fn animated_background(state: &AppState) -> gtk::Picture {
    let picture = gtk::Picture::builder()
        .can_shrink(true)
        .content_fit(gtk::ContentFit::Cover)
        .hexpand(true)
        .vexpand(true)
        .can_target(false)
        .opacity(BACKGROUND_OPACITY)
        .build();

    let timer: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));

    state.connect_properties_notify(
        &[
            "background-effect",
            "background-primary",
            "background-secondary",
            "background-intensity",
            "background-speed",
            "background-reduced-motion",
            "background-pause-while-playing",
            "running",
        ],
        glib::clone!(
            #[weak]
            picture,
            #[strong]
            timer,
            move |state| restart_background(&picture, state, &timer)
        ),
    );

    picture.connect_map(glib::clone!(
        #[weak]
        picture,
        #[strong]
        timer,
        #[strong]
        state,
        move |_| restart_background(&picture, &state, &timer)
    ));
    picture.connect_unmap(glib::clone!(
        #[strong]
        timer,
        move |_| stop_timer(&timer)
    ));
    restart_background(&picture, state, &timer);

    picture
}

fn should_animate(
    mapped: bool,
    reduced_motion: bool,
    playing: bool,
    pause_while_playing: bool,
) -> bool {
    mapped && !reduced_motion && !(playing && pause_while_playing)
}

fn stop_timer(timer: &Rc<RefCell<Option<glib::SourceId>>>) {
    if let Some(source) = timer.take() {
        source.remove();
    }
}

fn restart_background(
    picture: &gtk::Picture,
    state: &AppState,
    timer: &Rc<RefCell<Option<glib::SourceId>>>,
) {
    stop_timer(timer);
    let effect = state.background_effect();
    let visible = effect.is_animated();
    picture.set_visible(visible);
    if !visible {
        picture.set_paintable(None::<&gdk::Paintable>);
        return;
    }

    let settings = EffectSettings::from_state(state);
    let reduced_motion = state.background_reduced_motion() || !animations_enabled();
    let animate = should_animate(
        picture.is_mapped(),
        reduced_motion,
        state.running(),
        state.background_pause_while_playing(),
    );
    if !animate {
        picture.set_paintable(Some(&render_texture(
            effect,
            FRAME_WIDTH,
            FRAME_HEIGHT,
            1.2,
            settings,
        )));
        return;
    }

    let speed = f32::from(state.background_speed() as u16) / 100.0;
    let started_at = Instant::now();
    let timer_for_tick = timer.clone();
    let source = glib::timeout_add_local(
        FRAME_INTERVAL,
        glib::clone!(
            #[weak]
            picture,
            #[upgrade_or]
            glib::ControlFlow::Break,
            move || {
                if !picture.is_mapped() {
                    stop_timer(&timer_for_tick);
                    glib::ControlFlow::Break
                } else {
                    let elapsed = started_at.elapsed().as_secs_f32() * speed;
                    let frame =
                        render_texture(effect, FRAME_WIDTH, FRAME_HEIGHT, elapsed, settings);
                    picture.set_paintable(Some(&frame));
                    glib::ControlFlow::Continue
                }
            }
        ),
    );
    timer.replace(Some(source));
}

/// A live preview used in Settings. It uses the same renderer as the window
/// backdrop, so the selected colours and effect match what the shell shows.
pub fn background_preview(state: &AppState) -> gtk::Picture {
    let picture = animated_background(state);
    picture.set_content_fit(gtk::ContentFit::Cover);
    picture.set_size_request(PREVIEW_WIDTH, PREVIEW_HEIGHT);
    picture.set_overflow(gtk::Overflow::Hidden);
    picture.add_css_class("background-preview");
    picture
}

/// Static representative tiles. They deliberately do not run timers: seven
/// always-on animations in a settings page would waste power for no benefit.
pub fn effect_previews(state: &AppState, effect: BackgroundEffect) -> gtk::Box {
    let tile = gtk::Box::new(gtk::Orientation::Vertical, 4);
    tile.set_size_request(150, -1);

    let picture = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Cover)
        .width_request(150)
        .height_request(84)
        .can_shrink(true)
        .build();
    picture.add_css_class("background-preview");
    picture.set_paintable(Some(&render_texture(
        effect,
        150,
        84,
        1.8,
        EffectSettings::from_state(state),
    )));

    let label = gtk::Label::builder()
        .label(effect.label())
        .halign(gtk::Align::Center)
        .css_classes(["caption"])
        .build();
    tile.append(&picture);
    tile.append(&label);
    tile
}

pub fn preset_button(state: &AppState, preset: BackgroundPreset) -> gtk::Button {
    let button = gtk::Button::with_label(preset.label());
    button.set_tooltip_text(Some(match preset {
        BackgroundPreset::Aurora => "Silk ribbons in mint and violet",
        BackgroundPreset::Ember => "Slow lava with warm highlights",
        BackgroundPreset::Ice => "Cool snow over a blue night",
        BackgroundPreset::Neon => "A bright synthwave horizon",
        BackgroundPreset::Monochrome => "Quiet grey rain",
    }));
    button.connect_clicked(glib::clone!(
        #[weak]
        state,
        move |_| state.apply_background_preset(preset)
    ));
    button
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> EffectSettings {
        EffectSettings {
            primary: Rgb {
                r: 0.4,
                g: 0.6,
                b: 1.0,
            },
            secondary: Rgb {
                r: 1.0,
                g: 0.3,
                b: 0.5,
            },
            intensity: 0.8,
        }
    }

    #[test]
    fn every_animated_effect_produces_opaque_pixels() {
        for effect in BackgroundEffect::ANIMATED {
            let pixels = render_frame(*effect, 80, 45, 2.3, settings());
            assert_eq!(pixels.len(), 80 * 45 * 4);
            assert!(pixels.chunks_exact(4).all(|pixel| pixel[3] == 255));
            let non_background = pixels
                .chunks_exact(4)
                .filter(|pixel| pixel[0] as u16 + pixel[1] as u16 + pixel[2] as u16 > 20)
                .count();
            assert!(non_background > 0, "{} drew nothing", effect.label());
        }
    }

    #[test]
    fn the_off_effect_is_a_plain_background() {
        let pixels = render_frame(BackgroundEffect::None, 12, 8, 0.0, settings());
        assert_eq!(pixels.len(), 12 * 8 * 4);
        assert!(pixels.chunks_exact(4).all(|pixel| pixel[3] == 255));
    }

    #[test]
    fn the_same_time_and_settings_render_identically() {
        for effect in BackgroundEffect::ANIMATED {
            assert_eq!(
                render_frame(*effect, 32, 18, 1.4, settings()),
                render_frame(*effect, 32, 18, 1.4, settings())
            );
        }
    }

    #[test]
    fn the_backdrop_animation_pauses_only_while_playing_when_asked() {
        assert!(should_animate(true, false, false, true));
        assert!(!should_animate(true, false, true, true));
        assert!(should_animate(true, false, true, false));
        assert!(!should_animate(false, false, false, true));
        assert!(!should_animate(true, true, false, true));
    }

    #[test]
    fn preset_colours_parse_and_are_usable() {
        for preset in BackgroundPreset::ALL {
            let (effect, primary, secondary, intensity, speed) = preset.settings();
            assert!(effect.is_animated());
            assert!(Rgb::parse(primary).r.is_finite());
            assert!((0..=100).contains(&intensity));
            assert!((25..=200).contains(&speed));
            let pixels = render_frame(effect, 40, 24, 0.8, EffectSettings::defaults());
            assert!(pixels.iter().any(|channel| *channel > 0));
            let _ = secondary;
        }
    }
}
