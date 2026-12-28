use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;

/// A dish's ingredients and steps. A planner entry is that dish when its text matches the name,
/// so the planner stays free text...
#[model]
pub struct Recipe {
    pub id: i64,
    pub name: String,
    pub ingredients: Json<Vec<String>>,
    pub steps: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl Recipe {
    /// Every recipe, sorted by name the way people read it, whatever the case.
    pub async fn alphabetical() -> laravel::Result<Vec<Self>> {
        let mut recipes = Self::query().get().await?;
        recipes.sort_by_cached_key(|recipe| key(&recipe.name));

        Ok(recipes)
    }

    /// The recipe for a dish, counting "Pasta" and " pasta" as one, like the popular dishes do.
    pub async fn named(name: &str) -> laravel::Result<Option<Self>> {
        let recipes = Self::alphabetical().await?;

        Ok(Self::matching(&recipes, name).cloned())
    }

    /// The recipe among these that a planner entry names, if any.
    pub fn matching<'a>(recipes: &'a [Self], entry: &str) -> Option<&'a Self> {
        recipes.iter().find(|recipe| recipe.is_named(entry))
    }

    pub fn is_named(&self, name: &str) -> bool {
        key(&self.name) == key(name)
    }

    /// The ingredients worth keeping: trimmed, without blank ones.
    pub fn tidy<'a>(ingredients: impl IntoIterator<Item = &'a str>) -> Vec<String> {
        ingredients
            .into_iter()
            .map(str::trim)
            .filter(|ingredient| !ingredient.is_empty())
            .map(str::to_owned)
            .collect()
    }
}

fn key(name: &str) -> String {
    name.trim().to_lowercase()
}
