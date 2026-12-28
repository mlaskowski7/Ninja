use std::{fs, path::Path};

use anyhow::Context;
use ninja::art::{
    Canvas, HungryArt, ItemArt, KeepArt, NinjaArt, Outfit, SceneryArt, TERRAIN_MARGIN,
    TerrainStyle, TownArt, Villager, paint_terrain,
};

const SHEET_FOLDER: &str = "target/art";

fn main() -> anyhow::Result<()> {
    fs::create_dir_all(SHEET_FOLDER).context("creating the art sheet folder")?;
    save(&ninja::art::title(), "title")?;
    save(&scene(), "scene")?;
    save(&items(), "items")?;
    save(&town(), "town")?;
    save(&keep(), "keep")?;
    save(&icon(), "icon")
}

fn save(canvas: &Canvas, name: &str) -> anyhow::Result<()> {
    let path = Path::new(SHEET_FOLDER).join(name).with_extension("png");
    canvas
        .pixmap()
        .save_png(&path)
        .with_context(|| format!("saving {}", path.display()))
}

fn scene() -> Canvas {
    let mut sheet = Canvas::top_left(1280.0, 720.0);
    let scenery = SceneryArt::bamboo_road();
    for layer in [
        &scenery.sky,
        &scenery.mountains,
        &scenery.hills,
        &scenery.grove,
    ] {
        sheet.stamp(layer, (800.0, 380.0), 0.0);
    }
    let style = TerrainStyle::BAMBOO_ROAD;
    stamp_ground(&mut sheet, style, (-30.0, 560.0), (900.0, 220.0));
    stamp_ground(&mut sheet, style, (980.0, 500.0), (400.0, 260.0));
    stamp_ground(&mut sheet, style, (520.0, 350.0), (200.0, 44.0));
    let items = ItemArt::paint();
    sheet.stamp(&items.noodle_stand, (150.0, 476.0), 0.0);
    sheet.stamp(&items.sticky_bush, (690.0, 527.0), 0.0);
    sheet.stamp(&items.sawhorse, (1100.0, 470.0), 0.0);
    for (x, y) in [(560.0, 310.0), (620.0, 295.0), (680.0, 310.0)] {
        sheet.stamp(&items.fish_cake, (x, y), 0.0);
    }
    stamp_hero(&mut sheet, (380.0, 560.0));
    for (index, villager) in Villager::ALL.into_iter().enumerate() {
        stamp_hungry(&mut sheet, villager, (510.0 + index as f32 * 95.0, 560.0));
    }
    sheet.stamp(&scenery.foreground, (800.0, 420.0), 0.0);
    sheet
}

fn town() -> Canvas {
    let mut sheet = Canvas::top_left(1280.0, 720.0);
    let scenery = SceneryArt::lantern_night();
    for layer in [
        &scenery.sky,
        &scenery.mountains,
        &scenery.hills,
        &scenery.grove,
    ] {
        sheet.stamp(layer, (640.0, 380.0), 0.0);
    }
    let style = TerrainStyle::LANTERN_ROOFS;
    stamp_ground(&mut sheet, style, (-30.0, 560.0), (800.0, 420.0));
    let festival = TerrainStyle::FESTIVAL_ROOFS;
    stamp_ground(&mut sheet, festival, (900.0, 500.0), (460.0, 420.0));
    stamp_ground(&mut sheet, style, (560.0, 330.0), (200.0, 40.0));
    let art = TownArt::paint();
    sheet.stamp(&art.lamp, (100.0, 456.0), 0.0);
    sheet.stamp(&art.cat, (190.0, 518.0), 0.0);
    sheet.stamp(&art.chimney, (290.0, 514.0), 0.0);
    sheet.stamp(&art.laundry, (480.0, 470.0), 0.0);
    sheet.stamp(&art.parcel, (700.0, 500.0), 0.0);
    sheet.stamp(&art.fountain, (1100.0, 340.0), 0.0);
    sheet.stamp(&art.mortar, (1100.0, 470.0), 0.0);
    sheet.stamp(&scenery.foreground, (640.0, 380.0), 0.0);
    sheet
}

fn keep() -> Canvas {
    let mut sheet = Canvas::top_left(1280.0, 720.0);
    let scenery = SceneryArt::steam_keep();
    for layer in [
        &scenery.sky,
        &scenery.mountains,
        &scenery.hills,
        &scenery.grove,
    ] {
        sheet.stamp(layer, (640.0, 380.0), 0.0);
    }
    let style = TerrainStyle::KITCHEN_IRON;
    stamp_ground(&mut sheet, style, (-30.0, 560.0), (700.0, 420.0));
    let throne = TerrainStyle::THRONE_IRON;
    stamp_ground(&mut sheet, throne, (730.0, 560.0), (600.0, 420.0));
    let art = KeepArt::paint();
    sheet.stamp(&art.kettle_foot, (106.0, 552.0), 0.0);
    sheet.stamp(&art.kettle_foot, (138.0, 552.0), 0.0);
    sheet.stamp(&art.kettle, (120.0, 510.0), 0.0);
    sheet.stamp(&art.kettle_lid, (120.0, 470.0), 0.0);
    sheet.stamp(&art.hot_rice, (220.0, 440.0), 0.0);
    sheet.stamp(&art.gauge, (290.0, 500.0), 0.0);
    sheet.stamp(&art.gear, (390.0, 500.0), 0.0);
    sheet.stamp(&art.barrel, (500.0, 516.0), 0.0);
    sheet.stamp(&art.vent, (600.0, 548.0), 0.0);
    sheet.stamp(&art.steam_jet, (600.0, 420.0), 0.0);
    sheet.stamp(&art.shogun_body, (1000.0, 402.0), 0.0);
    sheet.stamp(&art.shogun_angry, (1000.0, 380.0), 0.0);
    sheet.stamp(&art.shogun_helmet, (1000.0, 212.0), 0.0);
    sheet.stamp(&art.gauntlet, (780.0, 330.0), 0.0);
    sheet.stamp(&art.shogun_happy, (300.0, 200.0), 0.0);
    sheet.stamp(&art.shogun_tired, (560.0, 200.0), 0.0);
    sheet.stamp(&scenery.foreground, (640.0, 380.0), 0.0);
    sheet
}

fn stamp_ground(sheet: &mut Canvas, style: TerrainStyle, (x, y): (f32, f32), size: (f32, f32)) {
    let ground = paint_terrain(size, style, x as u64);
    let (width, height) = ground.units();
    let center = (
        x - TERRAIN_MARGIN + width / 2.0,
        y - TERRAIN_MARGIN + height / 2.0,
    );
    sheet.stamp(&ground, center, 0.0);
}

fn stamp_hero(sheet: &mut Canvas, (x, y): (f32, f32)) {
    let art = NinjaArt::paint(Outfit::HERO);
    sheet.stamp(&art.sword, (x - 20.0, y - 34.0), 200.0);
    sheet.stamp(&art.hand, (x - 20.0, y - 22.0), 0.0);
    for link in 0..9 {
        let position = (
            x - 8.0 - link as f32 * 7.0,
            y - 40.0 - (link as f32 * 0.8).sin() * 4.0,
        );
        sheet.stamp(&art.scarf_shadow, position, 0.0);
    }
    for link in 0..9 {
        let position = (
            x - 8.0 - link as f32 * 7.0,
            y - 41.0 - (link as f32 * 0.8).sin() * 4.0,
        );
        sheet.stamp(&art.scarf_link, position, 0.0);
    }
    sheet.stamp(&art.foot, (x - 9.0, y - 7.0), 0.0);
    sheet.stamp(&art.foot, (x + 12.0, y - 7.0), 0.0);
    sheet.stamp(&art.body, (x, y - 26.0), 0.0);
    sheet.stamp(&art.head, (x + 3.0, y - 62.0), 0.0);
    sheet.stamp(&art.eyes_open, (x + 20.0, y - 60.0), 0.0);
    sheet.stamp(&art.hand, (x + 22.0, y - 26.0), 0.0);
}

fn stamp_hungry(sheet: &mut Canvas, villager: Villager, (x, y): (f32, f32)) {
    let art = HungryArt::paint(villager);
    sheet.stamp(&art.foot, (x + 10.0, y - 6.0), 0.0);
    sheet.stamp(&art.foot, (x - 10.0, y - 6.0), 0.0);
    sheet.stamp(&art.body, (x, y - 28.0), 0.0);
    sheet.stamp(&art.jaw, (x + 3.0, y - 50.0), 6.0);
    sheet.stamp(&art.head, (x, y - 72.0), 0.0);
    sheet.stamp(&art.hand, (x + 30.0, y - 40.0), -10.0);
    sheet.stamp(&art.hand, (x + 24.0, y - 28.0), 10.0);
}

fn items() -> Canvas {
    let art = ItemArt::paint();
    let hero = NinjaArt::paint(Outfit::HERO);
    let hungry = HungryArt::paint(Villager::Granny);
    let mut sheet = Canvas::top_left(1000.0, 460.0);
    sheet.fill(
        &ninja::art::Shape::rounded_rect((500.0, 230.0), (1000.0, 460.0), 1.0),
        tiny_skia::Color::from_rgba8(140, 200, 220, 255),
    );
    let row = [
        &art.chopsticks,
        &art.fish_cake,
        &art.onigiri,
        &art.onigiri_eaten,
        &art.log,
        &art.slash,
        &art.spark,
        &art.steam,
        &art.leaf,
        &hero.sword,
        &hero.head,
        &hero.eyes_open,
        &hero.eyes_blink,
        &hero.eyes_fierce,
        &hero.eyes_hurt,
        &hero.body,
        &hero.hand,
        &hero.foot,
        &hungry.head,
        &hungry.fed_head,
        &hungry.jaw,
        &art.noodle_stand,
    ];
    for (index, canvas) in row.into_iter().enumerate() {
        let position = (
            70.0 + (index % 8) as f32 * 122.0,
            70.0 + (index / 8) as f32 * 145.0,
        );
        sheet.stamp(canvas, position, 0.0);
    }
    sheet
}

fn icon() -> Canvas {
    let mut canvas = Canvas::centered(256.0, 256.0);
    let tile = ninja::art::Shape::rounded_rect((0.0, 0.0), (210.0, 210.0), 48.0);
    canvas.toon(&tile, 0x54c5ee);
    let art = NinjaArt::paint(Outfit::HERO);
    canvas.enlarged(1.75, |canvas| {
        canvas.stamp(&art.head, (4.0, 4.0), 0.0);
        canvas.stamp(&art.eyes_fierce, (20.0, 6.0), 0.0);
    });
    canvas
}
