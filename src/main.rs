use raylib::prelude::*;

use crate::ambadash::{
    core::{AmbadashAssets, AmbadashState},
    title::TitleInstance,
};

mod ambadash;
mod key_map;
mod vector2i;
mod asset {
    pub static SPRITESHEET: &[u8] = include_bytes!("../assets/spritesheet.png");
    pub static OVERLAY_WIN: &[u8] = include_bytes!("../assets/win_overlay.png");
    pub static FONT: &[u8] = include_bytes!("../assets/font.ttf");
    pub static BACKGROUND: &[u8] = include_bytes!("../assets/background.png");
    pub mod sounds {
        pub static ACCEPT: &[u8] = include_bytes!("../assets/sounds/accept.wav");
        pub static BLIP: &[u8] = include_bytes!("../assets/sounds/blip.wav");
        pub static CANCEL: &[u8] = include_bytes!("../assets/sounds/cancel.wav");
        pub static DIG: &[u8] = include_bytes!("../assets/sounds/dig.wav");
        pub static EXPLOSION: &[u8] = include_bytes!("../assets/sounds/explosion.wav");
        pub static FAIL: &[u8] = include_bytes!("../assets/sounds/fail.wav");
        pub static PICKUP: &[u8] = include_bytes!("../assets/sounds/pickup.wav");
        pub static PUSH: &[u8] = include_bytes!("../assets/sounds/push.wav");
        pub static START: &[u8] = include_bytes!("../assets/sounds/start.wav");
        pub static SUCCESS: &[u8] = include_bytes!("../assets/sounds/success.wav");
    }
}



fn main() {
    let (mut rl, thread) = raylib::init()
        .size(640, 480)
        .title("Ambadash!")
        .resizable()
        .build();

    rl.set_target_fps(60);

    static V_SIZE: (u32, u32) = (320, 240);
    let mut v_screen = rl
        .load_render_texture(&thread, V_SIZE.0, V_SIZE.1)
        .expect("[FATAL][BUG]failed to load texture");

    v_screen.set_texture_filter(&thread, TextureFilter::TEXTURE_FILTER_POINT);

    let audio = RaylibAudio::init_audio_device()
        .expect("[FATAL][BUG] failed to init audio device");

    let assets = load_assets(&mut rl, &thread, &audio);

    let mut instance = AmbadashState::Title(TitleInstance::default());

    let mut should_quit = false;
    while !rl.window_should_close() && !should_quit {
        let result = instance.update(&mut rl, &assets).expect("something went wrong");
        {
            let mut d = rl.begin_texture_mode(&thread, &mut v_screen);
            instance.draw(&mut d, &assets);
        }
        // Letter-box the app inside a 320x240 screen.
        letterbox(&thread, &mut rl, &mut v_screen);

        // Handle state switching
        use ambadash::core::Transition::*;
        match result {
            None => {}
            Switch(new) => instance = new,
            Quit => should_quit = true,
        }
    }
}

fn load_assets<'aud>(rl: &mut RaylibHandle, thread: &RaylibThread, audio: &'aud RaylibAudio) -> AmbadashAssets<'aud> {
    let atlas: Image = Image::load_image_from_mem(".png", asset::SPRITESHEET)
        .expect("Failed to load Image");

    let crop_atlas = |rl: &mut RaylibHandle, thread: &RaylibThread, i: u32| -> Texture2D {
        static CELL_SIZE: (u32, u32) = (16, 16);
        static CELLS: (u32, u32) = (4, 3);
        let mut cropped = atlas.clone();
        cropped.crop(Rectangle {
            x: CELL_SIZE.0 as f32 * ((i % CELLS.0) as f32),
            y: CELL_SIZE.1 as f32 * ((i / CELLS.0) as f32),
            width: CELL_SIZE.0 as f32,
            height: CELL_SIZE.1 as f32,
        });
        let tex = rl.load_texture_from_image(thread, &cropped).unwrap();
        tex.set_texture_filter(thread, TextureFilter::TEXTURE_FILTER_POINT);
        tex
    };

    let background = Image::load_image_from_mem(".png", asset::BACKGROUND).expect("[FATAL][BUG] cannot load texture]");
    let mut background = rl.load_texture_from_image(thread, &background).expect("");
    background.set_texture_wrap(thread, TextureWrap::TEXTURE_WRAP_REPEAT);


    let font = rl.load_font_from_memory(thread, ".ttf", asset::FONT, 8, None)
        .expect("[FATAL][BUG] Cannot load font.");

    let load_sfx = |bytes: &[u8]| -> Sound<'aud> {
        let wave = audio
            .new_wave_from_memory(".wav", bytes)
            .expect("[FATAL][BUG] Failed to load wave");

        audio
            .new_sound_from_wave(&wave)
            .expect("[FATAL][BUG] Failed to create sound from wave")
    };

    macro_rules! load_overlay {
        ($i:expr) => {{
            let img = Image::load_image_from_mem(".png", $i)
                .expect("failed to load Image");
            rl.load_texture_from_image(thread, &img).expect("[FATAL][BUG] Failed to load texture")
        }};
    }
    
    AmbadashAssets {
        font: font,
        background: background,

        player: crop_atlas(rl, thread, 0),
        rock: crop_atlas(rl, thread, 1),
        key: crop_atlas(rl, thread, 2),
        gem: crop_atlas(rl, thread, 3),
        dirt: crop_atlas(rl, thread, 4),
        wall: crop_atlas(rl, thread, 5),
        barrier: crop_atlas(rl, thread, 6),
        exit: crop_atlas(rl, thread, 7),
        explosion: crop_atlas(rl, thread, 8),

        overlay_win: load_overlay!(asset::OVERLAY_WIN),

        sfx_accept: load_sfx(asset::sounds::ACCEPT),
        sfx_blip: load_sfx(asset::sounds::BLIP),
        sfx_cancel: load_sfx(asset::sounds::CANCEL),
        sfx_dig: load_sfx(asset::sounds::DIG),
        sfx_explosion: load_sfx(asset::sounds::EXPLOSION),
        sfx_fail: load_sfx(asset::sounds::FAIL),
        sfx_pickup: load_sfx(asset::sounds::PICKUP),
        sfx_push: load_sfx(asset::sounds::PUSH),
        sfx_start: load_sfx(asset::sounds::START),
        sfx_success: load_sfx(asset::sounds::SUCCESS),
    }
}

fn letterbox(thread: &RaylibThread, rl: &mut RaylibHandle, v_screen: &mut RenderTexture2D) {
    static V_SIZE: (u32, u32) = (320, 240);

    let w_size = (rl.get_screen_width() as f32, rl.get_screen_height() as f32);
    let scalar = (w_size.0 / V_SIZE.0 as f32).min(w_size.1 / V_SIZE.1 as f32);
    {
        let mut d = rl.begin_drawing(thread);
        d.clear_background(Color::BLACK);
        d.draw_texture_pro(
            &v_screen,
            Rectangle {
                x: 0.0,
                y: 0.0,
                width: V_SIZE.0 as f32,
                height: -(V_SIZE.1 as f32),
            },
            Rectangle {
                x: w_size.0 / 2.0 - (V_SIZE.0 as f32 * scalar / 2.0),
                y: w_size.1 / 2.0 - (V_SIZE.1 as f32 * scalar / 2.0),
                width: V_SIZE.0 as f32 * scalar,
                height: V_SIZE.1 as f32 * scalar,
            },
            Vector2::zero(),
            0.0,
            Color::WHITE,
        );
    }
}
