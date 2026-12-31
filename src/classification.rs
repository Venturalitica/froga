//! The regulatory classes of a system, and the packages that each class leads to. Nothing is read or written here.
use crate::engine::Act;
use crate::output::object;
use crate::package::{Shelf, classifies, list};
use serde_json::Value;

/// The field of a classification that names its class.
pub const CLASS: &str = "regulatory_class";

/// The classification package that brings a type of act, if one of these does. The loader makes sure that it brings only one.
// [impl->feat~C-358~1] [impl->feat~C-357~1] [impl->feat~C-360~1]
pub fn classifier<'a>(packages: &[&'a Value], kind: &Value) -> Option<&'a Value> {
    let mut all = packages.iter().copied().filter(|package| classifies(package));
    all.find(|package| package["types"][0]["id"] == *kind)
}

/// Whether a package declares a class.
// [impl->feat~C-360~1]
pub fn declares(package: &Value, class: &Value) -> bool {
    list(package, "regulatory_classes").iter().any(|one| one["id"] == *class)
}

/// Whether a class leads to a package.
// [impl->feat~C-1278~1]
pub fn leads(class: &Value, id: &str) -> bool {
    list(class, "pending_activations").iter().any(|one| one == id)
}

/// The classification in force under each active package, which is the last of these approved acts.
// [impl->feat~C-1041~1]
pub fn in_force<'a>(acts: &[&'a Act], active: &[&'a Value]) -> Vec<(&'a Value, &'a Act)> {
    let all = active.iter().copied().filter(|package| classifies(package));
    all.filter_map(|package| {
        let last = acts.iter().rev().find(|act| act.content["type"] == package["types"][0]["id"]);
        last.map(|act| (package, *act))
    }).collect()
}

/// Each classification in force, as an answer shows it.
// [impl->feat~C-1041~1] [impl->feat~C-1454~1]
pub fn shown(given: &[(&Value, &Act)]) -> Value {
    let one = |(package, act): &(&Value, &Act)| {
        object(&[
            ("package", package["id"].clone()),
            ("act", act.identity.clone().into()),
            (CLASS, act.content[CLASS].clone()),
            ("regulated_product_legislation", package["regulated_product_legislation"].clone()),
        ])
    };
    given.iter().map(one).collect()
}

/// What each classification package of this executable declares, active or not: what a classification needs first, its
/// classes and the packages that each class leads to.
// [impl->feat~C-361~1] [impl->feat~C-358~1] [impl->feat~C-1454~1]
pub fn declared(shelf: &Shelf, needed: impl Fn(&Value) -> Value) -> Value {
    let one = |package: &Value| {
        let mut one = needed(package);
        one["type"] = package["types"][0]["id"].clone();
        for member in ["regulated_product_legislation", "regulatory_classes"] {
            one[member] = package[member].clone();
        }
        one
    };
    shelf.loaded.iter().filter(|package| classifies(package)).map(one).collect()
}
