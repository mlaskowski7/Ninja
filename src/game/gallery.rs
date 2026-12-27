use bevy::asset::RenderAssetUsages;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::art::{
    Canvas, HungryArt, ItemArt, NinjaArt, Outfit, PIXELS_PER_UNIT, SceneryArt, ScenicArt, Villager,
};

#[derive(Debug, Clone)]
pub struct Picture {
    image: Handle<Image>,
    size: Vec2,
}

impl Picture {
    pub fn develop(canvas: &Canvas, images: &mut Assets<Image>) -> Self {
        let pixmap = canvas.pixmap();
        let pixels = pixmap
            .pixels()
            .iter()
            .map(|pixel| pixel.demultiply())
            .flat_map(|color| [color.red(), color.green(), color.blue(), color.alpha()])
            .collect();
        let size = Extent3d {
            width: pixmap.width(),
            height: pixmap.height(),
            depth_or_array_layers: 1,
        };
        let image = Image::new(
            size,
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        Self {
            image: images.add(image),
            size: vec2(pixmap.width() as f32, pixmap.height() as f32) / PIXELS_PER_UNIT,
        }
    }

    pub fn sprite(&self) -> Sprite {
        Sprite {
            image: self.image.clone(),
            custom_size: Some(self.size),
            ..default()
        }
    }

    pub fn sprite_shrunk(&self, factor: f32) -> Sprite {
        Sprite {
            custom_size: Some(self.size / factor),
            ..self.sprite()
        }
    }

    pub fn image(&self) -> &Handle<Image> {
        &self.image
    }

    pub fn size(&self) -> Vec2 {
        self.size
    }
}

macro_rules! pictures {
    ($pictures:ident from $art:ty { $($field:ident),+ $(,)? }) => {
        #[derive(Debug, Clone)]
        pub struct $pictures {
            $(pub $field: Picture),+
        }

        impl $pictures {
            fn develop(art: &$art, images: &mut Assets<Image>) -> Self {
                Self { $($field: Picture::develop(&art.$field, images)),+ }
            }
        }
    };
}

pictures!(NinjaPictures from NinjaArt {
    head, eyes_open, eyes_blink, eyes_fierce, eyes_hurt, body, hand, foot, sword, scarf_link, scarf_shadow,
});
pictures!(HungryPictures from HungryArt { head, fed_head, jaw, body, hand, foot });
pictures!(ItemPictures from ItemArt {
    chopsticks, fish_cake, onigiri, onigiri_eaten, noodle_stand, lantern_glow, sticky_bush,
    sawhorse, log, slash, spark, steam, leaf, gate, sign, panel, shockwave,
});
pictures!(ScenicPictures from ScenicArt {
    stone_lantern, boulder, flowers, bunting, drum, cushion, teacup, small_key, wide_key,
    pot, chat_panel, auntie,
});
pictures!(SceneryPictures from SceneryArt { sky, mountains, hills, grove, foreground });

#[derive(Resource, Debug)]
pub struct Gallery {
    pub hero: NinjaPictures,
    pub suzu: NinjaPictures,
    pub items: ItemPictures,
    pub scenic: ScenicPictures,
    pub scenery: SceneryPictures,
    hungry: HashMap<Villager, HungryPictures>,
}

impl Gallery {
    pub fn hungry(&self, villager: Villager) -> &HungryPictures {
        &self.hungry[&villager]
    }
}

impl FromWorld for Gallery {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();
        let hungry = Villager::ALL
            .into_iter()
            .map(|villager| {
                (
                    villager,
                    HungryPictures::develop(&HungryArt::paint(villager), &mut images),
                )
            })
            .collect();
        Self {
            hero: NinjaPictures::develop(&NinjaArt::paint(Outfit::HERO), &mut images),
            suzu: NinjaPictures::develop(&NinjaArt::paint(Outfit::SUZU), &mut images),
            items: ItemPictures::develop(&ItemArt::paint(), &mut images),
            scenic: ScenicPictures::develop(&ScenicArt::paint(), &mut images),
            scenery: SceneryPictures::develop(&SceneryArt::bamboo_road(), &mut images),
            hungry,
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Gallery>();
}
