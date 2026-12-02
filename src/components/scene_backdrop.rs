use crate::components::imported_theme::brightness;
use crate::quadra::Message;
use crate::state::{Animations, BackgroundAnimation, BackgroundQuality, BackgroundSettings};
use iced::mouse::Cursor;
use iced::time::{Duration, Instant};
use iced::wgpu;
use iced::widget::shader::{self, Viewport};
use iced::{Color, Element, Event, Length, Rectangle, color, window};
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

const GLOW_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const LONGEST_STEP: Duration = Duration::from_millis(100);
const TIMELINE_LENGTH: Duration = Duration::from_secs(4 * 60 * 60);
const SETTLES_AFTER_NO_INPUT_FOR: Duration = Duration::from_secs(60);
const SETTLING_TIME: Duration = Duration::from_millis(2500);
const WAKING_TIME: Duration = Duration::from_millis(600);
const FADING_IN_TIME: Duration = Duration::from_millis(400);
const PRELUDE: &str = include_str!("scenes/prelude.wgsl");
const GLOW_PASS: &str = include_str!("scenes/glow.wgsl");
const FALLBACK: &str = include_str!("scenes/fallback.wgsl");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    Aurora,
    Embers,
    Leaves,
    Scanlines,
    Waves,
    Fireflies,
    Bokeh,
    Warp,
    Rain,
    Lava,
    Silk,
    Snow,
    Petals,
    Horizon,
    Lines,
    Facets,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    base: Color,
    lights: [Color; 3],
}

impl Scene {
    const ALL: [Scene; 16] = [
        Self::Aurora,
        Self::Embers,
        Self::Leaves,
        Self::Scanlines,
        Self::Waves,
        Self::Fireflies,
        Self::Bokeh,
        Self::Warp,
        Self::Rain,
        Self::Lava,
        Self::Silk,
        Self::Snow,
        Self::Petals,
        Self::Horizon,
        Self::Lines,
        Self::Facets,
    ];
    const COUNT: usize = Self::ALL.len();

    pub fn animation(self) -> BackgroundAnimation {
        match self {
            Self::Aurora => BackgroundAnimation::Aurora,
            Self::Embers => BackgroundAnimation::Embers,
            Self::Leaves => BackgroundAnimation::Leaves,
            Self::Scanlines => BackgroundAnimation::Scanlines,
            Self::Waves => BackgroundAnimation::Waves,
            Self::Fireflies => BackgroundAnimation::Fireflies,
            Self::Bokeh => BackgroundAnimation::Bokeh,
            Self::Warp => BackgroundAnimation::Warp,
            Self::Rain => BackgroundAnimation::Rain,
            Self::Lava => BackgroundAnimation::Lava,
            Self::Silk => BackgroundAnimation::Silk,
            Self::Snow => BackgroundAnimation::Snow,
            Self::Petals => BackgroundAnimation::Petals,
            Self::Horizon => BackgroundAnimation::Horizon,
            Self::Lines => BackgroundAnimation::Lines,
            Self::Facets => BackgroundAnimation::Facets,
        }
    }

    pub fn chosen(animation: BackgroundAnimation) -> Option<Self> {
        match animation {
            BackgroundAnimation::ThemeDefault | BackgroundAnimation::None => None,
            BackgroundAnimation::Aurora => Some(Self::Aurora),
            BackgroundAnimation::Embers => Some(Self::Embers),
            BackgroundAnimation::Leaves => Some(Self::Leaves),
            BackgroundAnimation::Scanlines => Some(Self::Scanlines),
            BackgroundAnimation::Waves => Some(Self::Waves),
            BackgroundAnimation::Fireflies => Some(Self::Fireflies),
            BackgroundAnimation::Bokeh => Some(Self::Bokeh),
            BackgroundAnimation::Warp => Some(Self::Warp),
            BackgroundAnimation::Rain => Some(Self::Rain),
            BackgroundAnimation::Lava => Some(Self::Lava),
            BackgroundAnimation::Silk => Some(Self::Silk),
            BackgroundAnimation::Snow => Some(Self::Snow),
            BackgroundAnimation::Petals => Some(Self::Petals),
            BackgroundAnimation::Horizon => Some(Self::Horizon),
            BackgroundAnimation::Lines => Some(Self::Lines),
            BackgroundAnimation::Facets => Some(Self::Facets),
        }
    }

    pub fn view(
        self,
        palette: Palette,
        motion: Animations,
        settings: BackgroundSettings,
    ) -> Element<'static, Message> {
        self.played(palette, motion, settings, Playing::Backdrop, Ground::Own)
    }

    pub fn over_picture(
        self,
        palette: Palette,
        motion: Animations,
        settings: BackgroundSettings,
    ) -> Element<'static, Message> {
        self.played(
            palette,
            motion,
            settings,
            Playing::Backdrop,
            Ground::Picture,
        )
    }

    pub fn preview(
        self,
        palette: Palette,
        motion: Animations,
        settings: BackgroundSettings,
    ) -> Element<'static, Message> {
        self.played(palette, motion, settings, Playing::Preview, Ground::Own)
    }

    fn played(
        self,
        palette: Palette,
        motion: Animations,
        settings: BackgroundSettings,
        playing: Playing,
        ground: Ground,
    ) -> Element<'static, Message> {
        shader::Shader::new(SceneBackdrop {
            scene: self,
            palette,
            motion,
            settings,
            playing,
            ground,
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    pub fn default_lights(self) -> &'static [Color] {
        const AURORA: [Color; 3] = [color!(0xff5fa2), color!(0x8f66ff), color!(0xf2e6ff)];
        const EMBERS: [Color; 2] = [color!(0xff661c), color!(0xffd180)];
        const LEAVES: [Color; 2] = [color!(0xfffbf1), color!(0x3c4a2c)];
        const SCANLINES: [Color; 1] = [color!(0x39ff7a)];
        const WAVES: [Color; 3] = [color!(0x2f6fd0), color!(0x19b5e6), color!(0x8be3f5)];
        const FIREFLIES: [Color; 2] = [color!(0xc8ff6a), color!(0xffd36a)];
        const BOKEH: [Color; 3] = [color!(0xff6fb5), color!(0x6fb7ff), color!(0xffd56f)];
        const WARP: [Color; 3] = [color!(0x5b4dff), color!(0xd6e6ff), color!(0xff9de2)];
        const RAIN: [Color; 2] = [color!(0x9ec9ff), color!(0xd2e2ff)];
        const LAVA: [Color; 3] = [color!(0xff4f6d), color!(0xffb347), color!(0x6a2cff)];
        const SILK: [Color; 3] = [color!(0x3a2cff), color!(0xc23bff), color!(0xffa6e8)];
        const SNOW: [Color; 2] = [color!(0xffffff), color!(0xbcd8ff)];
        const PETALS: [Color; 3] = [color!(0xffc2db), color!(0xff9cc4), color!(0xffe3ee)];
        const HORIZON: [Color; 3] = [color!(0xff3df2), color!(0xffb03a), color!(0x7a2cff)];
        const LINES: [Color; 2] = [color!(0x8c8c8c), color!(0xffffff)];
        const FACETS: [Color; 3] = [color!(0x4b52d6), color!(0x38d0ff), color!(0xa98cff)];
        match self {
            Self::Aurora => &AURORA,
            Self::Embers => &EMBERS,
            Self::Leaves => &LEAVES,
            Self::Scanlines => &SCANLINES,
            Self::Waves => &WAVES,
            Self::Fireflies => &FIREFLIES,
            Self::Bokeh => &BOKEH,
            Self::Warp => &WARP,
            Self::Rain => &RAIN,
            Self::Lava => &LAVA,
            Self::Silk => &SILK,
            Self::Snow => &SNOW,
            Self::Petals => &PETALS,
            Self::Horizon => &HORIZON,
            Self::Lines => &LINES,
            Self::Facets => &FACETS,
        }
    }

    pub fn light_names(self) -> &'static [&'static str] {
        match self {
            Self::Aurora => &["Lower curtain", "Upper curtain", "Stars"],
            Self::Embers => &["Flame", "Sparks"],
            Self::Leaves => &["Sunlight", "Shadow"],
            Self::Scanlines => &["Glow"],
            Self::Waves => &["Back wave", "Middle wave", "Front wave"],
            Self::Fireflies => &["Glow", "Second glow"],
            Self::Bokeh => &["First light", "Second light", "Third light"],
            Self::Warp => &["Nebula", "Stars", "Rare stars"],
            Self::Rain => &["Rain", "Lightning"],
            Self::Lava => &["Cool wax", "Hot wax", "Lamp glass"],
            Self::Silk => &["Deep fold", "Middle fold", "Highlight"],
            Self::Snow => &["Snowflakes", "Snowdrift"],
            Self::Petals => &["Haze", "First petals", "Second petals"],
            Self::Horizon => &["Grid", "Sun", "Haze"],
            Self::Lines => &["Lines", "Highlight"],
            Self::Facets => &["Facets", "Sweep", "Edges"],
        }
    }

    pub fn palette(self, base: Color, chosen: &[Option<Color>]) -> Palette {
        let mut lights = [Color::WHITE; 3];
        let defaults = self.default_lights();
        for (index, light) in lights.iter_mut().enumerate() {
            let fallback = defaults
                .get(index)
                .or(defaults.last())
                .copied()
                .unwrap_or(Color::WHITE);
            *light = chosen.get(index).copied().flatten().unwrap_or(fallback);
        }
        Palette {
            base: Color { a: 1.0, ..base },
            lights,
        }
    }

    fn frames_per_second(self) -> u32 {
        match self {
            Self::Leaves | Self::Bokeh | Self::Silk | Self::Lava | Self::Facets => 15,
            Self::Aurora
            | Self::Embers
            | Self::Scanlines
            | Self::Waves
            | Self::Fireflies
            | Self::Snow
            | Self::Petals
            | Self::Lines => 20,
            Self::Warp | Self::Rain | Self::Horizon => 30,
        }
    }

    fn paced_frames_per_second(self, quality: BackgroundQuality) -> u32 {
        let base = self.frames_per_second() as f32;
        (base * quality.pace_factor()).round().clamp(8.0, 60.0) as u32
    }

    pub fn uses_particles(self) -> bool {
        self.motes() > 0
    }

    fn mote_count(self, settings: BackgroundSettings) -> u32 {
        let base = self.motes() as f32;
        let count = base * settings.density_factor() * settings.quality.mote_factor();
        count.round().min(300.0) as u32
    }

    fn pixels_per_glow_texel(self) -> Option<f32> {
        match self {
            Self::Aurora | Self::Waves => Some(4.0),
            Self::Embers => Some(6.0),
            Self::Lava | Self::Silk => Some(6.0),
            Self::Leaves
            | Self::Fireflies
            | Self::Bokeh
            | Self::Warp
            | Self::Rain
            | Self::Snow
            | Self::Petals => Some(8.0),
            Self::Scanlines | Self::Horizon | Self::Lines | Self::Facets => None,
        }
    }

    fn motes(self) -> u32 {
        match self {
            Self::Aurora => 70,
            Self::Embers => 72,
            Self::Fireflies => 40,
            Self::Bokeh => 26,
            Self::Warp => 130,
            Self::Rain => 150,
            Self::Snow => 180,
            Self::Petals => 52,
            Self::Leaves
            | Self::Scanlines
            | Self::Waves
            | Self::Lava
            | Self::Silk
            | Self::Horizon
            | Self::Lines
            | Self::Facets => 0,
        }
    }

    fn mote_shape(self) -> (&'static str, &'static str) {
        match self {
            Self::Bokeh => ("shine_disc", "shine_disc_on_srgb"),
            Self::Petals => ("shine_petal", "shine_petal_on_srgb"),
            _ => ("shine", "shine_on_srgb"),
        }
    }

    fn mote_shade(self) -> (&'static str, &'static str) {
        match self {
            Self::Bokeh => ("shade_disc", "shade_disc_on_srgb"),
            Self::Petals => ("shade_petal", "shade_petal_on_srgb"),
            _ => ("shade", "shade_on_srgb"),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Aurora => "aurora",
            Self::Embers => "embers",
            Self::Leaves => "leaves",
            Self::Scanlines => "scanlines",
            Self::Waves => "waves",
            Self::Fireflies => "fireflies",
            Self::Bokeh => "bokeh",
            Self::Warp => "warp",
            Self::Rain => "rain",
            Self::Lava => "lava",
            Self::Silk => "silk",
            Self::Snow => "snow",
            Self::Petals => "petals",
            Self::Horizon => "horizon",
            Self::Lines => "lines",
            Self::Facets => "facets",
        }
    }

    fn shader_source(self) -> String {
        let own = match self {
            Self::Aurora => include_str!("scenes/aurora.wgsl"),
            Self::Embers => include_str!("scenes/embers.wgsl"),
            Self::Leaves => include_str!("scenes/leaves.wgsl"),
            Self::Scanlines => include_str!("scenes/scanlines.wgsl"),
            Self::Waves => include_str!("scenes/waves.wgsl"),
            Self::Fireflies => include_str!("scenes/fireflies.wgsl"),
            Self::Bokeh => include_str!("scenes/bokeh.wgsl"),
            Self::Warp => include_str!("scenes/warp.wgsl"),
            Self::Rain => include_str!("scenes/rain.wgsl"),
            Self::Lava => include_str!("scenes/lava.wgsl"),
            Self::Silk => include_str!("scenes/silk.wgsl"),
            Self::Snow => include_str!("scenes/snow.wgsl"),
            Self::Petals => include_str!("scenes/petals.wgsl"),
            Self::Horizon => include_str!("scenes/horizon.wgsl"),
            Self::Lines => include_str!("scenes/lines.wgsl"),
            Self::Facets => include_str!("scenes/facets.wgsl"),
        };
        let glow_pass = if self.pixels_per_glow_texel().is_some() {
            GLOW_PASS
        } else {
            ""
        };
        format!("{PRELUDE}\n{glow_pass}\n{own}")
    }
}

static BACKDROP_SHOWN_SCENES: AtomicU32 = AtomicU32::new(0);
static PREVIEW_SHOWN_SCENES: AtomicU32 = AtomicU32::new(0);

fn fully_shown_scenes(playing: Playing) -> &'static AtomicU32 {
    match playing {
        Playing::Backdrop => &BACKDROP_SHOWN_SCENES,
        Playing::Preview => &PREVIEW_SHOWN_SCENES,
    }
}

fn is_fully_shown(scene: Scene, playing: Playing) -> bool {
    fully_shown_scenes(playing).load(Ordering::Relaxed) & (1 << scene as u32) != 0
}

fn mark_fully_shown(scene: Scene, playing: Playing) {
    fully_shown_scenes(playing).fetch_or(1 << scene as u32, Ordering::Relaxed);
}

fn mark_failed(scene: Scene) {
    mark_fully_shown(scene, Playing::Backdrop);
    mark_fully_shown(scene, Playing::Preview);
}

const WARMING_UP: Duration = Duration::from_millis(2500);
const PREVIEW_STARTS_AT: Duration = Duration::from_secs(9);
const REDUCED_PACE: f32 = 0.35;
const REDUCED_FRAMES_PER_SECOND: u32 = 10;
const REDUCED_SETTLES_AFTER_NO_INPUT_FOR: Duration = Duration::from_secs(15);
const UNUSED_SLOTS_LAST: Duration = Duration::from_secs(3);
const LIGHT_WINDOW_BRIGHTNESS: f32 = 0.55;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Playing {
    Backdrop,
    Preview,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ground {
    Own,
    Picture,
}

struct SceneBackdrop {
    scene: Scene,
    palette: Palette,
    motion: Animations,
    settings: BackgroundSettings,
    playing: Playing,
    ground: Ground,
}

impl SceneBackdrop {
    fn rules(&self) -> Rules {
        let reduced = self.motion != Animations::Full;
        let frames_per_second = if reduced {
            REDUCED_FRAMES_PER_SECOND
        } else {
            self.scene.paced_frames_per_second(self.settings.quality)
        };
        Rules {
            interval: Duration::from_secs(1) / frames_per_second,
            top_pace: match self.motion {
                Animations::Full => 1.0,
                Animations::Reduced => REDUCED_PACE,
                Animations::Off => 0.0,
            },
            settles_after: if reduced {
                REDUCED_SETTLES_AFTER_NO_INPUT_FOR
            } else {
                SETTLES_AFTER_NO_INPUT_FOR
            },
            playing: self.playing,
            needs_warming: !is_fully_shown(self.scene, self.playing),
        }
    }
}

#[derive(Clone, Copy)]
struct Rules {
    interval: Duration,
    top_pace: f32,
    settles_after: Duration,
    playing: Playing,
    needs_warming: bool,
}

#[derive(Default)]
struct Clock {
    shown: Duration,
    pace: f32,
    last_frame: Option<Instant>,
    next_frame: Option<Instant>,
    last_input: Option<Instant>,
    warm_until: Option<Instant>,
    is_unfocused: bool,
    is_hovered: bool,
}

impl Clock {
    fn seconds(&self) -> f32 {
        (self.shown.as_secs_f64() % TIMELINE_LENGTH.as_secs_f64()) as f32
    }

    fn is_resting(&self) -> bool {
        self.last_frame.is_none()
    }

    fn wants_motion(&self, now: Instant, rules: Rules) -> bool {
        if self.is_unfocused || rules.top_pace == 0.0 {
            return false;
        }
        match rules.playing {
            Playing::Preview => self.is_hovered,
            Playing::Backdrop => self
                .last_input
                .is_none_or(|input| now.saturating_duration_since(input) < rules.settles_after),
        }
    }

    fn advance(&mut self, now: Instant, rules: Rules) -> Option<Instant> {
        if self.warm_until.is_none() && rules.playing == Playing::Preview {
            self.shown = PREVIEW_STARTS_AT;
        }
        let warm_until = *self.warm_until.get_or_insert(now + WARMING_UP);
        let is_warming_up =
            rules.needs_warming && (rules.playing == Playing::Preview || warm_until > now);
        let wants_motion = self.wants_motion(now, rules);
        if self.is_resting() && !wants_motion && !is_warming_up {
            return None;
        }
        self.last_input.get_or_insert(now);

        let step = self.last_frame.map_or(Duration::ZERO, |last_frame| {
            now.saturating_duration_since(last_frame).min(LONGEST_STEP)
        });
        self.last_frame = Some(now);
        let target = if wants_motion { rules.top_pace } else { 0.0 };
        self.pace = if self.pace < target {
            (self.pace + step.as_secs_f32() / WAKING_TIME.as_secs_f32()).min(target)
        } else {
            (self.pace - step.as_secs_f32() / SETTLING_TIME.as_secs_f32()).max(target)
        };
        self.shown += step.mul_f32(self.pace);

        if self.pace == 0.0 && !wants_motion && !is_warming_up {
            self.last_frame = None;
            self.next_frame = None;
            return None;
        }

        let due = self.next_frame.unwrap_or(now);
        if now < due {
            return Some(due);
        }
        let following = due + rules.interval;
        let next_frame = if following > now {
            following
        } else {
            now + rules.interval
        };
        self.next_frame = Some(next_frame);
        Some(next_frame)
    }

    fn notice_input(&mut self, now: Instant) -> bool {
        self.last_input = Some(now);
        self.is_resting() && !self.is_unfocused
    }
}

impl shader::Program<Message> for SceneBackdrop {
    type State = Clock;
    type Primitive = SceneFrame;

    fn update(
        &self,
        clock: &mut Clock,
        event: &Event,
        bounds: Rectangle,
        cursor: Cursor,
    ) -> Option<shader::Action<Message>> {
        let wakes = match event {
            Event::Window(window::Event::RedrawRequested(now)) => {
                return clock
                    .advance(*now, self.rules())
                    .map(shader::Action::request_redraw_at);
            }
            Event::Window(window::Event::Unfocused) => {
                clock.is_unfocused = true;
                false
            }
            Event::Window(window::Event::Focused) => {
                clock.is_unfocused = false;
                clock.notice_input(Instant::now())
            }
            Event::Mouse(_) | Event::Keyboard(_) | Event::Touch(_) => {
                let was_hovered = clock.is_hovered;
                clock.is_hovered = cursor.is_over(bounds);
                let noticed = clock.notice_input(Instant::now());
                match self.playing {
                    Playing::Backdrop => noticed,
                    Playing::Preview => clock.is_hovered && !was_hovered && clock.is_resting(),
                }
            }
            _ => false,
        };
        wakes.then(shader::Action::request_redraw)
    }

    fn draw(&self, clock: &Clock, _cursor: Cursor, bounds: Rectangle) -> SceneFrame {
        SceneFrame {
            scene: self.scene,
            palette: self.palette,
            seconds: clock.seconds() * self.settings.speed_factor(),
            settings: self.settings,
            motes: self.scene.mote_count(self.settings),
            ground: self.ground,
            preview: self.playing == Playing::Preview,
            place: [bounds.x, bounds.y, bounds.width, bounds.height]
                .map(|value| value.round() as i32),
        }
    }
}

#[derive(Debug)]
struct SceneFrame {
    scene: Scene,
    palette: Palette,
    seconds: f32,
    settings: BackgroundSettings,
    motes: u32,
    ground: Ground,
    preview: bool,
    place: [i32; 4],
}

const UNIFORM_FLOATS: usize = 36;

impl SceneFrame {
    fn uniforms(&self, bounds: &Rectangle, presence: f32) -> [f32; UNIFORM_FLOATS] {
        let mut uniforms = [0.0; UNIFORM_FLOATS];
        uniforms[..4].copy_from_slice(&[bounds.width, bounds.height, self.seconds, presence]);
        let intensity = self.settings.intensity_factor();
        let colors =
            std::iter::once(self.palette.base).chain(self.palette.lights.map(|light| Color {
                r: light.r * intensity,
                g: light.g * intensity,
                b: light.b * intensity,
                a: light.a,
            }));
        for (index, color) in colors.enumerate() {
            let srgb = [color.r, color.g, color.b, color.a];
            uniforms[4 + index * 4..8 + index * 4].copy_from_slice(&srgb);
            uniforms[20 + index * 4..24 + index * 4].copy_from_slice(&color.into_linear());
        }
        uniforms
    }

    fn is_on_light_window(&self) -> bool {
        brightness(self.palette.base) > LIGHT_WINDOW_BRIGHTNESS
    }
}

impl shader::Primitive for SceneFrame {
    type Pipeline = ScenePipeline;

    fn prepare(
        &self,
        pipeline: &mut ScenePipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bounds: &Rectangle,
        viewport: &Viewport,
    ) {
        let mut presence = pipeline.presence_of(self.scene, self.preview);
        let slot = pipeline.slot_for(device, self.place);
        let uniforms = self.uniforms(bounds, presence);
        queue.write_buffer(
            &pipeline.slots[slot].uniforms,
            0,
            bytemuck::cast_slice(&uniforms),
        );
        if !pipeline.prepare_painter(device, self.scene) {
            return;
        }
        if self.preview && presence < 1.0 {
            presence = 1.0;
            mark_fully_shown(self.scene, Playing::Preview);
            queue.write_buffer(
                &pipeline.slots[slot].uniforms,
                0,
                bytemuck::cast_slice(&self.uniforms(bounds, presence)),
            );
        }

        if let Some(pixels_per_texel) = self.scene.pixels_per_glow_texel() {
            let pixels_per_texel = pixels_per_texel * self.glow_scale(&device.limits());

            let texels_per_point = viewport.scale_factor() / pixels_per_texel;
            pipeline.fit_glow_to(device, slot, glow_size(bounds, texels_per_point));
            pipeline.paint_glow(device, queue, self.scene, slot);
        }
    }

    fn draw(&self, pipeline: &ScenePipeline, render_pass: &mut wgpu::RenderPass<'_>) -> bool {
        let Some(slot) = pipeline.slots.iter().find(|slot| slot.place == self.place) else {
            return true;
        };
        let Some(painter) = pipeline.painter(self.scene) else {
            if self.ground == Ground::Own {
                render_pass.set_bind_group(0, &slot.scene_group, &[]);
                render_pass.set_pipeline(&pipeline.fallback);
                render_pass.draw(0..3, 0..1);
            }
            return true;
        };
        render_pass.set_bind_group(0, &slot.scene_group, &[]);
        if painter.glow.is_some() {
            let Some(glow) = &slot.glow else {
                return true;
            };
            render_pass.set_bind_group(1, &glow.group, &[]);
        }
        render_pass.set_pipeline(match self.ground {
            Ground::Own => &painter.show,
            Ground::Picture => &painter.light_only,
        });
        render_pass.draw(0..3, 0..1);
        let motes = if self.is_on_light_window() {
            &painter.shades
        } else {
            &painter.motes
        };
        if let Some(motes) = motes {
            render_pass.set_pipeline(motes);
            render_pass.draw(0..4, 0..self.motes);
        }
        true
    }
}

impl SceneFrame {
    fn glow_scale(&self, limits: &wgpu::Limits) -> f32 {
        if self.settings.quality == BackgroundQuality::Automatic
            && limits.max_texture_dimension_2d < 8192
        {
            2.0
        } else {
            self.settings.quality.glow_factor()
        }
    }
}

fn glow_size(bounds: &Rectangle, texels_per_point: f32) -> (u32, u32) {
    let texels = |length: f32| ((length * texels_per_point).ceil() as u32).max(1);
    (texels(bounds.width), texels(bounds.height))
}

struct ScenePipeline {
    format: wgpu::TextureFormat,
    scene_layout: wgpu::BindGroupLayout,
    glow_layout: wgpu::BindGroupLayout,
    layouts: Layouts,
    sampler: wgpu::Sampler,
    fallback: wgpu::RenderPipeline,
    slots: Vec<Slot>,
    painters: [PainterSlot; Scene::COUNT],
}

struct Slot {
    place: [i32; 4],
    uniforms: wgpu::Buffer,
    scene_group: wgpu::BindGroup,
    glow: Option<GlowTexture>,
    used_at: Instant,
}

#[derive(Default)]
enum PainterSlot {
    #[default]
    Unstarted,
    Compiling(thread::JoinHandle<Painter>),
    Ready(Painter, Instant),
    Failed,
}

#[derive(Clone)]
struct Layouts {
    scene_only: wgpu::PipelineLayout,
    with_glow: wgpu::PipelineLayout,
}

struct GlowTexture {
    size: (u32, u32),
    view: wgpu::TextureView,
    group: wgpu::BindGroup,
}

struct Painter {
    glow: Option<wgpu::RenderPipeline>,
    show: wgpu::RenderPipeline,
    light_only: wgpu::RenderPipeline,
    motes: Option<wgpu::RenderPipeline>,
    shades: Option<wgpu::RenderPipeline>,
}

impl ScenePipeline {
    fn prepare_painter(&mut self, device: &wgpu::Device, scene: Scene) -> bool {
        if matches!(self.painters[scene as usize], PainterSlot::Ready(..)) {
            return true;
        }
        if matches!(self.painters[scene as usize], PainterSlot::Failed) {
            return false;
        }
        if self.painters.iter().enumerate().any(|(index, slot)| {
            index != scene as usize
                && matches!(slot, PainterSlot::Compiling(thread) if !thread.is_finished())
        }) {
            return false;
        }
        let slot = &mut self.painters[scene as usize];
        *slot = match std::mem::take(slot) {
            PainterSlot::Unstarted => {
                let (device, format, layouts) = (device.clone(), self.format, self.layouts.clone());
                PainterSlot::Compiling(thread::spawn(move || {
                    Painter::new(&device, scene, format, &layouts)
                }))
            }
            PainterSlot::Compiling(compiling) if compiling.is_finished() => {
                match compiling.join() {
                    Ok(painter) => PainterSlot::Ready(painter, Instant::now()),
                    Err(_) => {
                        mark_failed(scene);
                        PainterSlot::Failed
                    }
                }
            }
            unchanged => unchanged,
        };
        matches!(slot, PainterSlot::Ready(..))
    }

    fn painter(&self, scene: Scene) -> Option<&Painter> {
        match &self.painters[scene as usize] {
            PainterSlot::Ready(painter, _) => Some(painter),
            PainterSlot::Unstarted | PainterSlot::Compiling(_) | PainterSlot::Failed => None,
        }
    }

    fn presence_of(&self, scene: Scene, preview: bool) -> f32 {
        match &self.painters[scene as usize] {
            PainterSlot::Ready(_, ready_at) => {
                let presence =
                    (ready_at.elapsed().as_secs_f32() / FADING_IN_TIME.as_secs_f32()).min(1.0);
                if presence == 1.0 {
                    let playing = if preview {
                        Playing::Preview
                    } else {
                        Playing::Backdrop
                    };
                    mark_fully_shown(scene, playing);
                }
                presence
            }
            PainterSlot::Unstarted | PainterSlot::Compiling(_) | PainterSlot::Failed => 0.0,
        }
    }

    fn slot_for(&mut self, device: &wgpu::Device, place: [i32; 4]) -> usize {
        let now = Instant::now();
        self.slots.retain(|slot| {
            slot.place == place || now.duration_since(slot.used_at) < UNUSED_SLOTS_LAST
        });
        if let Some(index) = self.slots.iter().position(|slot| slot.place == place) {
            self.slots[index].used_at = now;
            return index;
        }
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("scene"),
            size: std::mem::size_of::<[f32; UNIFORM_FLOATS]>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let scene_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene"),
            layout: &self.scene_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        self.slots.push(Slot {
            place,
            uniforms,
            scene_group,
            glow: None,
            used_at: now,
        });
        self.slots.len() - 1
    }

    fn fit_glow_to(&mut self, device: &wgpu::Device, slot: usize, size: (u32, u32)) {
        if self.slots[slot]
            .glow
            .as_ref()
            .is_some_and(|glow| glow.size == size)
        {
            return;
        }
        let view = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("scene glow"),
                size: wgpu::Extent3d {
                    width: size.0,
                    height: size.1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: GLOW_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default());
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene glow"),
            layout: &self.glow_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        self.slots[slot].glow = Some(GlowTexture { size, view, group });
    }

    fn paint_glow(&self, device: &wgpu::Device, queue: &wgpu::Queue, scene: Scene, slot: usize) {
        let Some(painter) = self.painter(scene) else {
            return;
        };
        let slot = &self.slots[slot];
        let (Some(paint), Some(glow)) = (&painter.glow, &slot.glow) else {
            return;
        };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("scene glow"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene glow"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &glow.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(paint);
            pass.set_bind_group(0, &slot.scene_group, &[]);
            pass.draw(0..3, 0..1);
        }
        queue.submit([encoder.finish()]);
    }
}

impl shader::Pipeline for ScenePipeline {
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let scene_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scene"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let glow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scene glow"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let layouts = Layouts {
            scene_only: device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("scene"),
                bind_group_layouts: &[&scene_layout],
                push_constant_ranges: &[],
            }),
            with_glow: device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("scene with glow"),
                bind_group_layouts: &[&scene_layout, &glow_layout],
                push_constant_ranges: &[],
            }),
        };
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("scene glow"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..wgpu::SamplerDescriptor::default()
        });
        let fallback_source = format!("{PRELUDE}\n{FALLBACK}");
        let fallback_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("scene fallback"),
            source: wgpu::ShaderSource::Wgsl(fallback_source.into()),
        });
        let fallback = render_pipeline(
            device,
            &fallback_module,
            Drawing {
                label: "scene fallback",
                layout: &layouts.scene_only,
                vertex: "cover",
                fragment: if format.is_srgb() {
                    "fallback_on_srgb"
                } else {
                    "fallback"
                },
                target: opaque(format),
                topology: wgpu::PrimitiveTopology::TriangleList,
            },
        );

        Self {
            format,
            scene_layout,
            glow_layout,
            layouts,
            sampler,
            fallback,
            slots: Vec::new(),
            painters: Default::default(),
        }
    }
}

struct Drawing<'a> {
    label: &'a str,
    layout: &'a wgpu::PipelineLayout,
    vertex: &'a str,
    fragment: &'a str,
    target: wgpu::ColorTargetState,
    topology: wgpu::PrimitiveTopology,
}

impl Painter {
    fn new(
        device: &wgpu::Device,
        scene: Scene,
        format: wgpu::TextureFormat,
        layouts: &Layouts,
    ) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(scene.name()),
            source: wgpu::ShaderSource::Wgsl(scene.shader_source().into()),
        });
        let on_srgb = format.is_srgb();
        let has_glow = scene.pixels_per_glow_texel().is_some();

        let glow = has_glow.then(|| {
            render_pipeline(
                device,
                &module,
                Drawing {
                    label: "scene glow",
                    layout: &layouts.scene_only,
                    vertex: "cover",
                    fragment: "paint_glow",
                    target: opaque(GLOW_FORMAT),
                    topology: wgpu::PrimitiveTopology::TriangleList,
                },
            )
        });
        let covering = |fragment, target| {
            render_pipeline(
                device,
                &module,
                Drawing {
                    label: scene.name(),
                    layout: if has_glow {
                        &layouts.with_glow
                    } else {
                        &layouts.scene_only
                    },
                    vertex: "cover",
                    fragment,
                    target,
                    topology: wgpu::PrimitiveTopology::TriangleList,
                },
            )
        };
        let show = covering(
            if on_srgb { "show_on_srgb" } else { "show" },
            opaque(format),
        );
        let light_only = covering(
            if on_srgb {
                "light_only_on_srgb"
            } else {
                "light_only"
            },
            adding_light(format),
        );
        let mote_pipeline = |(fragment, fragment_on_srgb): (&str, &str), target| {
            (scene.motes() > 0).then(|| {
                render_pipeline(
                    device,
                    &module,
                    Drawing {
                        label: "scene motes",
                        layout: &layouts.scene_only,
                        vertex: "place_mote",
                        fragment: if on_srgb { fragment_on_srgb } else { fragment },
                        target,
                        topology: wgpu::PrimitiveTopology::TriangleStrip,
                    },
                )
            })
        };
        let motes = mote_pipeline(scene.mote_shape(), adding_light(format));
        let shades = mote_pipeline(scene.mote_shade(), laying_ink(format));

        Self {
            glow,
            show,
            light_only,
            motes,
            shades,
        }
    }
}

fn opaque(format: wgpu::TextureFormat) -> wgpu::ColorTargetState {
    wgpu::ColorTargetState {
        format,
        blend: None,
        write_mask: wgpu::ColorWrites::ALL,
    }
}

fn laying_ink(format: wgpu::TextureFormat) -> wgpu::ColorTargetState {
    wgpu::ColorTargetState {
        format,
        blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        write_mask: wgpu::ColorWrites::ALL,
    }
}

fn adding_light(format: wgpu::TextureFormat) -> wgpu::ColorTargetState {
    wgpu::ColorTargetState {
        format,
        blend: Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        }),
        write_mask: wgpu::ColorWrites::ALL,
    }
}

fn render_pipeline(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    drawing: Drawing<'_>,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(drawing.label),
        layout: Some(drawing.layout),
        vertex: wgpu::VertexState {
            module,
            entry_point: Some(drawing.vertex),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState {
            topology: drawing.topology,
            ..wgpu::PrimitiveState::default()
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some(drawing.fragment),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &[Some(drawing.target)],
        }),
        multiview: None,
        cache: None,
    })
}

#[cfg(test)]
mod tests {
    use super::{
        BackgroundAnimation, BackgroundQuality, BackgroundSettings, Clock, Duration, Ground,
        Instant, LONGEST_STEP, Palette, Playing, REDUCED_PACE, Rectangle, Rules,
        SETTLES_AFTER_NO_INPUT_FOR, SETTLING_TIME, Scene, SceneFrame, glow_size, is_fully_shown,
        mark_fully_shown,
    };
    use crate::state::Choice;
    use iced::Color;
    use iced::wgpu;

    const INTERVAL: Duration = Duration::from_millis(50);

    fn backdrop() -> Rules {
        Rules {
            interval: INTERVAL,
            top_pace: 1.0,
            settles_after: SETTLES_AFTER_NO_INPUT_FOR,
            playing: Playing::Backdrop,
            needs_warming: true,
        }
    }

    #[test]
    fn previews_of_ready_scenes_ask_for_no_frames() {
        let mut clock = Clock::default();
        let preview = Rules {
            playing: Playing::Preview,
            needs_warming: false,
            ..backdrop()
        };
        assert_eq!(clock.advance(Instant::now(), preview), None);
    }

    #[test]
    fn preview_and_backdrop_completion_are_separate() {
        mark_fully_shown(Scene::Horizon, Playing::Preview);
        assert!(is_fully_shown(Scene::Horizon, Playing::Preview));
        assert!(!is_fully_shown(Scene::Horizon, Playing::Backdrop));
        mark_fully_shown(Scene::Horizon, Playing::Backdrop);
        assert!(is_fully_shown(Scene::Horizon, Playing::Backdrop));
    }

    #[test]
    fn unready_previews_warm_until_their_first_frame() {
        let start = Instant::now();
        let mut clock = Clock::default();
        let preview = Rules {
            playing: Playing::Preview,
            ..backdrop()
        };
        assert!(clock.advance(start, preview).is_some());
        clock.is_hovered = true;
        assert!(
            clock
                .advance(start + Duration::from_millis(10), preview)
                .is_some()
        );
    }

    fn run_until_settled(clock: &mut Clock, start: Instant) -> Instant {
        let mut now = start;
        while let Some(frame) = clock.advance(now, backdrop()) {
            assert!(frame > now);
            now = frame;
            assert!(now < start + Duration::from_secs(600));
        }
        now
    }

    #[test]
    fn schedules_frames_at_the_scene_rate() {
        let start = Instant::now();
        let mut clock = Clock::default();
        assert_eq!(clock.advance(start, backdrop()), Some(start + INTERVAL));
        assert_eq!(
            clock.advance(start + INTERVAL, backdrop()),
            Some(start + INTERVAL * 2)
        );
    }

    #[test]
    fn redraws_between_frames_keep_the_schedule() {
        let start = Instant::now();
        let mut clock = Clock::default();
        clock.advance(start, backdrop());
        let early = start + INTERVAL / 3;
        assert_eq!(clock.advance(early, backdrop()), Some(start + INTERVAL));
    }

    #[test]
    fn settles_after_a_minute_without_input() {
        let start = Instant::now();
        let mut clock = Clock::default();
        let settled_at = run_until_settled(&mut clock, start);
        assert!(settled_at >= start + SETTLES_AFTER_NO_INPUT_FOR);
        assert!(settled_at <= start + SETTLES_AFTER_NO_INPUT_FOR + SETTLING_TIME + INTERVAL * 2);
        assert_eq!(clock.advance(settled_at + INTERVAL, backdrop()), None);
    }

    #[test]
    fn input_wakes_a_settled_scene() {
        let start = Instant::now();
        let mut clock = Clock::default();
        let settled_at = run_until_settled(&mut clock, start);
        let moved_at = settled_at + Duration::from_secs(5);
        assert!(clock.notice_input(moved_at));
        assert!(clock.advance(moved_at, backdrop()).is_some());
    }

    #[test]
    fn losing_focus_settles_the_scene_until_it_comes_back() {
        let start = Instant::now();
        let mut clock = Clock::default();
        clock.advance(start, backdrop());
        clock.is_unfocused = true;
        let settled_at = run_until_settled(&mut clock, start + INTERVAL);
        assert!(settled_at <= start + SETTLING_TIME + INTERVAL * 3);
        assert!(!clock.notice_input(settled_at));
        clock.is_unfocused = false;
        assert!(clock.notice_input(settled_at));
    }

    #[test]
    fn a_long_gap_moves_the_scene_by_at_most_one_step() {
        let start = Instant::now();
        let mut clock = Clock::default();
        clock.advance(start, backdrop());
        clock.advance(start + Duration::from_secs(30), backdrop());
        assert!(clock.seconds() <= LONGEST_STEP.as_secs_f32());
    }

    #[test]
    fn previews_only_move_while_hovered() {
        let start = Instant::now();
        let mut clock = Clock::default();
        let preview = Rules {
            playing: Playing::Preview,
            needs_warming: false,
            ..backdrop()
        };
        let mut now = start;
        while let Some(frame) = clock.advance(now, preview) {
            now = frame;
        }
        let still = clock.seconds();
        assert!(now < start + Duration::from_secs(4));
        clock.is_hovered = true;
        let hovered_at = now + Duration::from_secs(1);
        let mut frame = clock.advance(hovered_at, preview);
        for _ in 0..40 {
            frame = frame.and_then(|frame| clock.advance(frame, preview));
        }
        assert!(clock.seconds() > still);
    }

    #[test]
    fn reduced_motion_runs_slower() {
        let start = Instant::now();
        let mut clock = Clock::default();
        let reduced = Rules {
            top_pace: REDUCED_PACE,
            ..backdrop()
        };
        let mut now = start;
        for _ in 0..100 {
            now = clock.advance(now, reduced).unwrap();
        }
        assert!(clock.pace <= REDUCED_PACE);
        assert!(clock.seconds() < (now - start).as_secs_f32() * REDUCED_PACE + 0.01);
    }

    #[test]
    fn scenes_round_trip_to_their_animation_ids() {
        for animation in BackgroundAnimation::ALL {
            if let Some(scene) = Scene::chosen(*animation) {
                assert_eq!(scene.animation(), *animation);
            }
        }
    }

    #[test]
    fn the_seven_showcase_scenes_are_distinct_shaders() {
        let showcase = [
            Scene::Warp,
            Scene::Rain,
            Scene::Lava,
            Scene::Silk,
            Scene::Snow,
            Scene::Petals,
            Scene::Horizon,
        ];
        let mut sources = Vec::new();
        for scene in showcase {
            let source = scene.shader_source();
            assert!(!source.contains("placeholder"), "{}", scene.name());
            assert!(
                !sources.contains(&source),
                "{} repeats a shader",
                scene.name()
            );
            sources.push(source);
        }
        assert_eq!(sources.len(), 7);
    }

    #[test]
    fn quality_changes_pacing_and_particle_counts() {
        let base = BackgroundSettings::default();
        let low = BackgroundSettings {
            quality: BackgroundQuality::Low,
            ..base
        };
        let high = BackgroundSettings {
            quality: BackgroundQuality::High,
            ..base
        };
        assert!(Scene::Rain.paced_frames_per_second(BackgroundQuality::Low) < 30);
        assert!(Scene::Rain.paced_frames_per_second(BackgroundQuality::High) > 30);
        assert!(Scene::Rain.mote_count(low) < Scene::Rain.mote_count(base));
        assert!(Scene::Snow.mote_count(high) > Scene::Snow.mote_count(base));
        assert!(
            Scene::Rain.mote_count(BackgroundSettings {
                density: 150,
                ..high
            }) <= 300
        );
    }

    #[test]
    fn only_particle_effects_offer_density() {
        assert!(Scene::Warp.uses_particles());
        assert!(Scene::Rain.uses_particles());
        assert!(Scene::Snow.uses_particles());
        assert!(Scene::Petals.uses_particles());
        assert!(!Scene::Lava.uses_particles());
        assert!(!Scene::Silk.uses_particles());
        assert!(!Scene::Horizon.uses_particles());
    }

    #[test]
    fn automatic_quality_backs_off_on_small_texture_limits() {
        let frame = SceneFrame {
            scene: Scene::Rain,
            palette: Palette {
                base: Color::BLACK,
                lights: [Color::WHITE; 3],
            },
            seconds: 0.0,
            settings: BackgroundSettings::default(),
            motes: 100,
            ground: Ground::Own,
            preview: false,
            place: [0, 0, 800, 600],
        };
        let small = wgpu::Limits {
            max_texture_dimension_2d: 4096,
            ..wgpu::Limits::default()
        };
        let large = wgpu::Limits {
            max_texture_dimension_2d: 16384,
            ..wgpu::Limits::default()
        };
        assert_eq!(frame.glow_scale(&small), 2.0);
        assert_eq!(frame.glow_scale(&large), 1.0);

        let low = SceneFrame {
            settings: BackgroundSettings {
                quality: BackgroundQuality::Low,
                ..BackgroundSettings::default()
            },
            ..frame
        };
        assert_eq!(low.glow_scale(&large), 2.0);
    }

    #[test]
    fn intensity_scales_lights_but_not_the_base() {
        let frame = SceneFrame {
            scene: Scene::Silk,
            palette: Palette {
                base: Color::from_rgb(0.2, 0.3, 0.4),
                lights: [Color::from_rgb(0.5, 0.6, 0.7); 3],
            },
            seconds: 0.0,
            settings: BackgroundSettings {
                intensity: 50,
                ..BackgroundSettings::default()
            },
            motes: 0,
            ground: Ground::Own,
            preview: false,
            place: [0, 0, 800, 600],
        };
        let uniforms = frame.uniforms(&Rectangle::default(), 1.0);
        assert_eq!(uniforms[4..7], [0.2, 0.3, 0.4]);
        assert!((uniforms[8] - 0.25).abs() < 1e-6);
        assert!((uniforms[9] - 0.3).abs() < 1e-6);
    }

    #[test]
    fn glow_texture_rounds_up_and_never_vanishes() {
        let window = Rectangle::new(iced::Point::ORIGIN, iced::Size::new(801.0, 600.0));
        assert_eq!(glow_size(&window, 0.25), (201, 150));
        assert_eq!(glow_size(&Rectangle::default(), 0.25), (1, 1));
    }

    fn render_showcase(
        pipeline: &mut super::ScenePipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target: &wgpu::Texture,
        size: (u32, u32),
        frame: &SceneFrame,
    ) -> Vec<u8> {
        for _ in 0..400 {
            if pipeline.prepare_painter(device, frame.scene) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(
            pipeline.painter(frame.scene).is_some(),
            "{} never finished compiling",
            frame.scene.name()
        );
        let bounds = Rectangle::new(
            iced::Point::ORIGIN,
            iced::Size::new(size.0 as f32, size.1 as f32),
        );
        let slot = pipeline.slot_for(device, frame.place);
        queue.write_buffer(
            &pipeline.slots[slot].uniforms,
            0,
            bytemuck::cast_slice(&frame.uniforms(&bounds, 1.0)),
        );
        if let Some(pixels_per_texel) = frame.scene.pixels_per_glow_texel() {
            let pixels_per_texel = pixels_per_texel * frame.glow_scale(&device.limits());
            pipeline.fit_glow_to(device, slot, glow_size(&bounds, 1.0 / pixels_per_texel));
            pipeline.paint_glow(device, queue, frame.scene, slot);
        }
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("background preview"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("background preview"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            let painter = pipeline.painter(frame.scene).unwrap();
            let slot_data = &pipeline.slots[slot];
            pass.set_bind_group(0, &slot_data.scene_group, &[]);
            if painter.glow.is_some() {
                pass.set_bind_group(1, &slot_data.glow.as_ref().unwrap().group, &[]);
            }
            pass.set_pipeline(&painter.show);
            pass.draw(0..3, 0..1);
            if let Some(motes) = &painter.motes {
                pass.set_pipeline(motes);
                pass.draw(0..4, 0..frame.motes);
            }
        }

        let unpadded = size.0 * 4;
        let padded = unpadded.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
            * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("background preview readback"),
            size: (padded * size.1) as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: target,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(size.1),
                },
            },
            wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([encoder.finish()]);

        let slice = readback.slice(..);
        let (sender, receiver) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("the GPU answers");
        receiver
            .recv()
            .expect("the readback finishes")
            .expect("the readback succeeds");
        let mapped = slice.get_mapped_range();
        let mut pixels = Vec::with_capacity((unpadded * size.1) as usize);
        for row in 0..size.1 as usize {
            let start = row * padded as usize;
            pixels.extend_from_slice(&mapped[start..start + unpadded as usize]);
        }
        drop(mapped);
        readback.unmap();
        pixels
    }

    fn preview_texture(device: &wgpu::Device, size: (u32, u32)) -> wgpu::Texture {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("background preview"),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    }

    fn preview_frame(
        scene: Scene,
        palette: Palette,
        settings: BackgroundSettings,
        seconds: f32,
        size: (u32, u32),
    ) -> SceneFrame {
        SceneFrame {
            scene,
            palette,
            seconds,
            settings,
            motes: scene.mote_count(settings),
            ground: Ground::Own,
            preview: false,
            place: [0, 0, size.0 as i32, size.1 as i32],
        }
    }

    #[test]
    #[ignore = "writes GPU-rendered background evidence to background-previews/"]
    fn renders_background_evidence() {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let adapter = async_io::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: None,
            force_fallback_adapter: false,
        }))
        .expect("a GPU adapter for background previews");
        let (device, queue) = async_io::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("background evidence"),
            ..wgpu::DeviceDescriptor::default()
        }))
        .expect("a GPU device for background previews");
        let mut pipeline = <super::ScenePipeline as iced::widget::shader::Pipeline>::new(
            &device,
            &queue,
            wgpu::TextureFormat::Rgba8UnormSrgb,
        );
        let base = Color::from_rgb(0.025, 0.025, 0.045);
        let directory = std::path::PathBuf::from(
            std::env::var("QUADRA_BACKGROUND_PREVIEW_DIR")
                .unwrap_or_else(|_| "background-previews".to_owned()),
        );
        std::fs::create_dir_all(&directory).unwrap();
        let still_size = (960, 540);
        let still_target = preview_texture(&device, still_size);

        let showcase = [
            Scene::Warp,
            Scene::Rain,
            Scene::Lava,
            Scene::Silk,
            Scene::Snow,
            Scene::Petals,
            Scene::Horizon,
        ];
        for scene in showcase {
            let palette = scene.palette(base, &[]);
            let frame = preview_frame(
                scene,
                palette,
                BackgroundSettings::default(),
                10.0,
                still_size,
            );
            let pixels = render_showcase(
                &mut pipeline,
                &device,
                &queue,
                &still_target,
                still_size,
                &frame,
            );
            ::image::save_buffer(
                directory.join(format!("{}.png", scene.name())),
                &pixels,
                still_size.0,
                still_size.1,
                ::image::ColorType::Rgba8,
            )
            .unwrap();
        }

        for (name, scene, colors, settings) in [
            (
                "custom-blue-warp",
                Scene::Warp,
                vec![
                    Some(Color::from_rgb8(0x4c, 0x6f, 0xff)),
                    Some(Color::from_rgb8(0xb3, 0x88, 0xff)),
                    Some(Color::from_rgb8(0xe8, 0xf0, 0xff)),
                ],
                BackgroundSettings::default(),
            ),
            (
                "custom-pink-silk",
                Scene::Silk,
                vec![
                    Some(Color::from_rgb8(0xff, 0x4f, 0xc8)),
                    Some(Color::from_rgb8(0x7b, 0x5c, 0xff)),
                    Some(Color::from_rgb8(0xff, 0xe0, 0xf4)),
                ],
                BackgroundSettings::default(),
            ),
            (
                "custom-monochrome-snow",
                Scene::Snow,
                vec![
                    Some(Color::from_rgb8(0xff, 0xff, 0xff)),
                    Some(Color::from_rgb8(0xc8, 0xd4, 0xe6)),
                ],
                BackgroundSettings::default(),
            ),
            (
                "low-quality-warp",
                Scene::Warp,
                Vec::new(),
                BackgroundSettings {
                    quality: BackgroundQuality::Low,
                    ..BackgroundSettings::default()
                },
            ),
        ] {
            let palette = scene.palette(base, &colors);
            let frame = preview_frame(scene, palette, settings, 10.0, still_size);
            let pixels = render_showcase(
                &mut pipeline,
                &device,
                &queue,
                &still_target,
                still_size,
                &frame,
            );
            ::image::save_buffer(
                directory.join(format!("{name}.png")),
                &pixels,
                still_size.0,
                still_size.1,
                ::image::ColorType::Rgba8,
            )
            .unwrap();
        }

        if std::env::var_os("QUADRA_BACKGROUND_VIDEO").is_some() {
            let video_size = (640, 360);
            let video_target = preview_texture(&device, video_size);
            for scene in showcase {
                let frames = directory.join("frames").join(scene.name());
                std::fs::create_dir_all(&frames).unwrap();
                for index in 0..72 {
                    let frame = preview_frame(
                        scene,
                        scene.palette(base, &[]),
                        BackgroundSettings::default(),
                        10.0 + index as f32 / 24.0,
                        video_size,
                    );
                    let pixels = render_showcase(
                        &mut pipeline,
                        &device,
                        &queue,
                        &video_target,
                        video_size,
                        &frame,
                    );
                    ::image::save_buffer(
                        frames.join(format!("{index:03}.png")),
                        &pixels,
                        video_size.0,
                        video_size.1,
                        ::image::ColorType::Rgba8,
                    )
                    .unwrap();
                }
            }
        }
    }

    #[test]
    fn every_scene_shader_is_valid_wgsl() {
        for scene in Scene::ALL {
            let source = scene.shader_source();
            let module = naga::front::wgsl::parse_str(&source).unwrap_or_else(|error| {
                panic!("{}: {}", scene.name(), error.emit_to_string(&source))
            });
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::default(),
            )
            .validate(&module)
            .unwrap_or_else(|error| panic!("{}: {error:?}", scene.name()));
        }

        let source = format!("{}\n{}", super::PRELUDE, super::FALLBACK);
        let module = naga::front::wgsl::parse_str(&source)
            .unwrap_or_else(|error| panic!("fallback: {}", error.emit_to_string(&source)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::default(),
        )
        .validate(&module)
        .unwrap_or_else(|error| panic!("fallback: {error:?}"));
    }
}
