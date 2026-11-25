//! Chore-A-Gry, the Fyrox (WebGL2 in the browser, OpenGL on the desktop) client: a plugin that
//! runs `chore_core::app::App` and draws its scene description with Fyrox. Everything that is
//! not Fyrox-specific lives in the `chore_core` crate (`../core`).
mod backend;

use chore_core::{js, tex};

use chore_core::app::App;
use chore_core::gfx::Caps;
use fyrox::graph::prelude::*;
use fyrox::{
    core::{
        algebra::{UnitQuaternion, Vector3},
        color::Color,
        pool::Handle,
        reflect::prelude::*,
        visitor::prelude::*,
    },
    event::{DeviceEvent, ElementState, Event, MouseButton, MouseScrollDelta, WindowEvent},
    gui::{message::UiMessage, UserInterface},
    keyboard::{KeyCode, PhysicalKey},
    plugin::{error::GameResult, Plugin, PluginContext, PluginRegistrationContext},
    scene::{
        base::BaseBuilder,
        camera::CameraBuilder,
        light::{directional::DirectionalLightBuilder, BaseLightBuilder},
        node::Node,
        transform::TransformBuilder,
        Scene,
    },
};

// Re-export the engine.
pub use fyrox;

struct State {
    /// the page has been told the game can be shown: only once the first frame's meshes are in
    told_ready: bool,
    app: App,
    backend: backend::Backend,
    scene: Handle<Scene>,
    camera: Handle<Node>,
    /// the one sun, dimmed with the ambient light when the camera is under a roof
    sun: Handle<Node>,
    indoor: f32,
    /// the hour the light was last set for
    hour: f32,
}

fn smooth(x: f32, a: f32, b: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn rgb(c: [f32; 3]) -> Color {
    let b = |v: f32| (v.clamp(0.0, 255.0)) as u8;
    Color::opaque(b(c[0]), b(c[1]), b(c[2]))
}

/// The light at an hour, as near as this renderer can follow the WebGPU client's
/// (`webgpu/src/sky.rs`): the sun's height (`chore_core::sun`) decides how dark it is. The one
/// directional light keeps the painted sun's direction (its shadows and the painted dome stay
/// together): it is the sun by day, warm and weaker when the sun is low, and the moon's cool light
/// after dark. The flat fill goes from the daylight grey-blue to a moonlit blue that still shows
/// faces and walls.
struct Lighting {
    /// 0 by day .. 1 at night
    dark: f32,
    /// 0..1: the sun low on the horizon (dawn and dusk)
    glow: f32,
    light: f32,
    light_rgb: [f32; 3],
    fill: [f32; 3],
}

impl Lighting {
    fn at(hour: f32) -> Lighting {
        let el = chore_core::sun::sun_at(hour)[1].clamp(-1.0, 1.0).asin().to_degrees();
        let dark = 1.0 - smooth(el, -5.0, 9.0);
        let sun = smooth(el, -3.0, 10.0);
        let glow = smooth(el, -9.0, -1.0) * (1.0 - smooth(el, 2.0, 10.0));
        let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
        let sun_rgb = mix([255.0, 226.0, 190.0], [255.0, 178.0, 120.0], glow);
        let moon_rgb = [150.0, 172.0, 235.0];
        let light = 4.6 * sun + 1.4 * (1.0 - sun);
        let fill_day = mix([128.0, 138.0, 158.0], [150.0, 130.0, 128.0], glow * 0.5);
        Lighting { dark, glow, light, light_rgb: mix(moon_rgb, sun_rgb, sun), fill: mix(fill_day, [62.0, 72.0, 105.0], dark) }
    }
}

#[derive(Default)]
struct Holder(Option<Box<State>>);

impl std::fmt::Debug for Holder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("State")
    }
}

#[derive(Default, Visit, Reflect, Debug)]
#[reflect(non_cloneable)]
pub struct Game {
    #[visit(skip)]
    #[reflect(hidden)]
    state: Holder,
}

fn key_bit(code: KeyCode) -> u32 {
    match code {
        KeyCode::KeyW | KeyCode::ArrowUp => js::K_W,
        KeyCode::KeyS | KeyCode::ArrowDown => js::K_S,
        KeyCode::KeyA | KeyCode::ArrowLeft => js::K_A,
        KeyCode::KeyD | KeyCode::ArrowRight => js::K_D,
        KeyCode::ShiftLeft | KeyCode::ShiftRight => js::K_SHIFT,
        KeyCode::Space => js::K_SPACE,
        KeyCode::KeyF | KeyCode::KeyE | KeyCode::Enter => js::K_USE,
        KeyCode::Digit1 => js::K_1,
        KeyCode::Digit2 => js::K_2,
        KeyCode::Digit3 => js::K_3,
        KeyCode::Digit4 => js::K_4,
        KeyCode::KeyX => js::K_CANCEL,
        _ => 0,
    }
}

impl Plugin for Game {
    fn register(&self, _context: PluginRegistrationContext) -> GameResult {
        Ok(())
    }

    fn init(&mut self, _scene_path: Option<&str>, context: PluginContext) -> GameResult {
        let mut scene = Scene::new();
        scene.rendering_options.ambient_lighting_color = Color::opaque(128, 138, 158);
        scene.rendering_options.environment_lighting_source = fyrox::scene::EnvironmentLightingSource::AmbientColor;
        scene.set_skybox(None);
        let camera = CameraBuilder::new(BaseBuilder::new()).with_fov(58.0f32.to_radians()).with_z_near(0.3).with_z_far(2400.0).build(&mut scene.graph).to_base();
        // low morning sun over the sea
        let sd = tex::sun_dir();
        let dir = -Vector3::new(sd[0], sd[1], sd[2]);
        let q = UnitQuaternion::rotation_between(&Vector3::new(0.0, -1.0, 0.0), &dir).unwrap_or_else(UnitQuaternion::identity);
        let sun = DirectionalLightBuilder::new(
            BaseLightBuilder::new(BaseBuilder::new().with_local_transform(TransformBuilder::new().with_local_rotation(q).build()))
                .with_color(Color::opaque(255, 226, 190))
                .with_intensity(4.6)
                .with_scatter_enabled(false),
        )
        .build(&mut scene.graph)
        .to_base();
        let backend = backend::Backend::new();
        // this renderer has no sky of its own (the core paints one on a dome) and draws no levels
        // of detail, no sprites (fire and smoke come as plain nodes) and no lights but the one
        // sun; it follows the hour with that light, the fill and the dome's tint (`Lighting`),
        // and the core lights the lamps and the cars' lamps after dark
        let app = App::new(Caps { sky_dome: true, lod: false, time_of_day: true, sprites: false, lights: false });
        let scene = context.scenes.add(scene);
        self.state.0 = Some(Box::new(State { told_ready: false, app, backend, scene, camera, sun, indoor: 0.0, hour: -1.0 }));
        Ok(())
    }

    fn on_deinit(&mut self, _context: PluginContext) -> GameResult {
        Ok(())
    }

    fn update(&mut self, context: &mut PluginContext) -> GameResult {
        let Some(st) = self.state.0.as_mut() else { return Ok(()) };
        st.app.frame(context.dt);
        if let Ok(scene) = context.scenes.try_get_mut(st.scene) {
            st.backend.apply(&mut st.app.scene, scene);
            if !st.told_ready {
                // the whole loaded map (every cell within the load radius) is now in the scene
                st.told_ready = true;
                js::ready();
            }
            // under a roof (the warehouse, `chore_core::docks`) the roof's shadow keeps the sun
            // out; the flat fill (all this renderer has inside) is taken down a little, the sun a
            // little more, so that the inside reads as dim and is still workable
            let indoor = (st.app.scene.indoor * 20.0).round() / 20.0;
            let hour = (st.app.hour * 20.0).round() / 20.0;
            if indoor != st.indoor || hour != st.hour {
                st.indoor = indoor;
                st.hour = hour;
                let l = Lighting::at(hour);
                st.backend.set_hour(l.dark, l.glow);
                let k = 1.0 - 0.12 * indoor;
                if let Some(d) = scene.graph[st.sun].cast_mut::<fyrox::scene::light::directional::DirectionalLight>() {
                    d.base_light_mut().set_intensity(l.light * (1.0 - 0.25 * indoor));
                    d.base_light_mut().set_color(rgb(l.light_rgb));
                }
                scene.rendering_options.ambient_lighting_color = rgb(l.fill.map(|v| v * k));
            }
            let cam = st.app.camera();
            let q = UnitQuaternion::face_towards(&(cam.target - cam.pos), &Vector3::y());
            scene.graph[st.camera].local_transform_mut().set_position(cam.pos).set_rotation(q);
            // a story shot's lens (core/src/story): the field of view follows `cam.fov`
            if let Some(c) = scene.graph[st.camera].cast_mut::<fyrox::scene::camera::Camera>() {
                if let fyrox::scene::camera::Projection::Perspective(p) = c.projection() {
                    if (p.fov - cam.fov).abs() > 1e-4 {
                        c.set_projection(fyrox::scene::camera::Projection::Perspective(fyrox::scene::camera::PerspectiveProjection { fov: cam.fov, z_near: 0.3, z_far: 2400.0 }));
                    }
                }
            }
        }
        Ok(())
    }

    fn on_os_event(&mut self, event: &Event<()>, _context: PluginContext) -> GameResult {
        // Desktop executor input. In the browser the page feeds input through `js`.
        if cfg!(target_arch = "wasm32") {
            return Ok(());
        }
        let Some(st) = self.state.0.as_mut().map(|s| &mut s.app) else { return Ok(()) };
        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::KeyboardInput { event, .. } => {
                    if let PhysicalKey::Code(code) = event.physical_key {
                        let bit = key_bit(code);
                        if event.state == ElementState::Pressed {
                            if st.keys & bit == 0 {
                                st.pressed |= bit;
                            }
                            st.keys |= bit;
                        } else {
                            st.keys &= !bit;
                        }
                    }
                }
                WindowEvent::MouseInput { state, button, .. } => {
                    if *button == MouseButton::Left {
                        if *state == ElementState::Pressed {
                            st.keys |= js::K_FIRE;
                        } else {
                            st.keys &= !js::K_FIRE;
                        }
                    }
                }
                WindowEvent::MouseWheel { delta, .. } => {
                    let y = match delta {
                        MouseScrollDelta::LineDelta(_, y) => *y,
                        MouseScrollDelta::PixelDelta(p) => p.y as f32,
                    };
                    st.wheel += if y > 0.0 { -1 } else { 1 };
                }
                _ => {}
            },
            Event::DeviceEvent { event: DeviceEvent::MouseMotion { delta }, .. } => {
                st.mdx += delta.0 as f32;
                st.mdy += delta.1 as f32;
            }
            _ => {}
        }
        Ok(())
    }

    fn on_ui_message(&mut self, _context: &mut PluginContext, _message: &UiMessage, _ui_handle: Handle<UserInterface>) -> GameResult {
        Ok(())
    }
}
