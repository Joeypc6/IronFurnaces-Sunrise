//! Generator recipes and furnace workstations for Sunrise's built-in JEI.

use std::sync::Arc;

use ::jei::api::*;
use mod_api::*;

use crate::{
    screen::grouped,
    util::{get_i, item_key},
};

const REGULAR: &str = "ironfurnaces:generator_regular";
const BLASTING: &str = "ironfurnaces:generator_blasting";
const SMOKING: &str = "ironfurnaces:generator_smoking";
const GENERATOR: &str = "ironfurnaces:augment_generator";

pub(crate) struct Plugin {
    icon: Option<ItemStack>,
    catalysts: Vec<(&'static str, ItemStack)>,
}

impl Plugin {
    pub(crate) fn new(host: &dyn ClientHost) -> Self {
        let stack = |id| item_key(host, id).and_then(|key| ItemStack::new(key, 1));
        let mut catalysts = vec![
            (BLASTING, "ironfurnaces:augment_blasting"),
            (SMOKING, "ironfurnaces:augment_smoking"),
            (recipe_types::BLASTING, "ironfurnaces:augment_blasting"),
            (recipe_types::SMOKING, "ironfurnaces:augment_smoking"),
            (recipe_types::SMELTING, "ironfurnaces:augment_factory"),
        ];
        let atm = item_key(host, "allthemodium:allthemodium_ingot").is_some();
        for furnace in crate::furnace::FURNACES {
            let atm_tier = ["allthemodium", "vibranium", "unobtainium"]
                .iter()
                .any(|material| furnace.contains(material));
            if !atm_tier || atm {
                catalysts.push((recipe_types::SMELTING, furnace));
            }
        }
        Self {
            icon: stack(GENERATOR),
            catalysts: catalysts
                .into_iter()
                .filter_map(|(category, item)| stack(item).map(|stack| (category, stack)))
                .collect(),
        }
    }
}

impl JeiPlugin for Plugin {
    fn plugin_uid(&self) -> String {
        "ironfurnaces:generators".into()
    }

    fn register_categories(&self, registration: &mut CategoryRegistration) {
        for (id, title) in [
            (REGULAR, "ironfurnaces.jei_category_regular"),
            (BLASTING, "ironfurnaces.jei_category_blasting"),
            (SMOKING, "ironfurnaces.jei_category_smoking"),
        ] {
            registration.add_category(Arc::new(GeneratorCategory {
                id,
                title,
                icon: self.icon.clone(),
            }));
        }
    }

    fn register_recipe_catalysts(&self, registration: &mut CatalystRegistration) {
        for (category, stack) in &self.catalysts {
            registration.add_item_catalyst(RecipeTypeId::new(*category), stack.clone());
        }
    }

    fn register_recipes(&self, host: &dyn ClientHost, registration: &mut RecipeRegistration) {
        let mut keys = host.item_keys();
        keys.sort_by(|a, b| a.id(host).cmp(&b.id(host)));
        for item in keys {
            let Some(id) = item.id(host) else { continue };
            let Some(stack) = ItemStack::new(item, 1) else {
                continue;
            };
            let burn = if id == "ironfurnaces:rainbow_coal" {
                200
            } else {
                host.item_burn_time(item).unwrap_or(0)
            };
            if burn > 0 {
                add_recipe(
                    registration,
                    REGULAR,
                    &id,
                    vec![stack.clone()],
                    i64::from(burn) * 20,
                );
            }
            if let Some(Tag::Compound(food)) = host.item_default_component(item, "minecraft:food") {
                let nutrition = get_i(&food, "nutrition", 0);
                if nutrition > 0 {
                    add_recipe(
                        registration,
                        SMOKING,
                        &id,
                        vec![stack],
                        i64::from(nutrition) * 800 * 40,
                    );
                }
            }
        }
        for (i, (items, energy)) in crate::recipes::generator_all(host).into_iter().enumerate() {
            let stacks = items
                .iter()
                .filter_map(|id| item_key(host, id).and_then(|key| ItemStack::new(key, 1)))
                .collect();
            add_recipe(
                registration,
                BLASTING,
                &i.to_string(),
                stacks,
                i64::from(energy),
            );
        }
    }
}

struct GeneratorRecipe {
    inputs: Vec<ItemStack>,
    energy: i64,
}

fn add_recipe(
    registration: &mut RecipeRegistration,
    category: &str,
    key: &str,
    inputs: Vec<ItemStack>,
    energy: i64,
) {
    if !inputs.is_empty() {
        registration.add_recipe_with_id(
            RecipeTypeId::new(category),
            format!("{category}/{}", key.replace(':', "/")),
            GeneratorRecipe { inputs, energy },
        );
    }
}

struct GeneratorCategory {
    id: &'static str,
    title: &'static str,
    icon: Option<ItemStack>,
}

impl RecipeCategory for GeneratorCategory {
    fn recipe_type(&self) -> RecipeTypeId {
        RecipeTypeId::new(self.id)
    }

    fn title(&self) -> Text {
        Text::translate(self.title, vec![])
    }

    fn width(&self) -> i32 {
        68
    }

    fn height(&self) -> i32 {
        52
    }

    fn icon(&self) -> Option<CategoryIcon> {
        self.icon
            .clone()
            .map(TypedIngredient::Item)
            .map(CategoryIcon::Ingredient)
    }

    fn set_recipe(
        &self,
        builder: &mut RecipeLayoutBuilder,
        recipe: &RegisteredRecipe,
        _: &FocusGroup,
    ) {
        if let Some(data) = recipe.downcast_ref::<GeneratorRecipe>() {
            let slot = builder.add_input_slot(1, 18);
            slot.draw_background = false;
            slot.add_item_stacks(data.inputs.iter().cloned());
        }
    }

    fn draw(
        &self,
        recipe: &RegisteredRecipe,
        _: &[RecipeSlot],
        draw: &mut dyn DrawContext,
        [x, y]: [f32; 2],
        _: [f32; 2],
        _: i32,
    ) {
        draw.sprite(
            "ironfurnaces:gui/jei",
            [0.0, 0.0, 68.0, 42.0],
            [x, y, 68.0, 42.0],
            None,
        );
        if let Some(data) = recipe.downcast_ref::<GeneratorRecipe>() {
            let energy = grouped(data.energy.clamp(0, i64::from(i32::MAX)) as i32);
            draw.text(
                &format!("{energy} RF"),
                [x + 1.0, y + 44.0],
                0xFF404040,
                false,
            );
        }
    }
}
