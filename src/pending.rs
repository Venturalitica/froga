//! The activations that somebody still has to propose, and what they wait for. Nothing is read or written here.
use crate::catalog::{ACTIVATION, among, chain, chosen, deactivates};
use crate::classification::{CLASS, classifier, in_force, leads};
use crate::engine::{Act, Record, approved};
use crate::output::object;
use crate::package::{PRODUCT, Shelf, classifies, text};
use serde_json::Value;

/// The act that dismisses an activation that nobody has proposed, with its reason.
pub const DISMISSAL: &str = "froga/base:activation_dismissal";

/// Whether a package is one of a legislation on regulated products: the package that classifies, one that its classes lead
/// to, or one that any of them builds on. This version cannot attest an approval, and without that nobody can take away
/// one of these packages.
// [impl->feat~C-1450~1] [impl->feat~C-1451~1] [impl->feat~C-1454~1]
fn regulated(shelf: &Shelf, id: &str) -> bool {
    let laws = shelf.loaded.iter().filter(|package| package["regulated_product_legislation"] == true);
    let mut roots = laws.flat_map(|law| {
        let classes = law["regulatory_classes"].as_array().into_iter().flatten();
        [&law["id"]].into_iter().chain(classes.flat_map(|class| class["pending_activations"].as_array().into_iter().flatten()))
    });
    roots.any(|root| {
        let below = shelf.loaded.iter().filter(|package| package["id"] == *root).flat_map(|package| chain(shelf, package));
        [root == id, below.into_iter().any(|package| package["id"] == id)].contains(&true)
    })
}

/// Whether an act asks for a package: it activates the package, or it gives a class that leads to it.
// [impl->feat~C-1450~1] [impl->feat~C-1278~1]
fn asks(shelf: &Shelf, act: &Act, id: &str) -> bool {
    let activates = [act.content["type"] == ACTIVATION, act.content["package"] == id, !deactivates(act)] == [true; 3];
    [activates, given(shelf, act, id)].contains(&true)
}

/// Whether an act gives a class that leads to a package.
// [impl->feat~C-1278~1]
fn given(shelf: &Shelf, act: &Act, id: &str) -> bool {
    let all: Vec<&Value> = shelf.loaded.iter().collect();
    let classes = classifier(&all, &act.content["type"]).into_iter().flat_map(|law| law["regulatory_classes"].as_array().into_iter().flatten());
    classes.filter(|class| class["id"] == act.content[CLASS]).any(|class| leads(class, id))
}

/// Whether an act is about one package, and has this type.
// [impl->feat~C-1450~1] [impl->feat~C-1451~1]
fn about(act: &Act, kind: &str, id: &str) -> bool {
    [act.content["type"] == kind, act.content["package"] == id] == [true, true]
}

/// The acts that would take a package away if their approval were attested. An act that dismisses or deactivates it counts
/// if nothing asked for the package later. An act that changes or deactivates a classification counts if it
/// comes after the last class of that legislation that led to the package. To activate the legislation again undoes its
/// deactivation.
// [impl->feat~C-1450~1] [impl->feat~C-1451~1]
fn withheld<'a>(shelf: &Shelf, acts: &[&'a Act], id: &str) -> Vec<&'a str> {
    let asked = acts.iter().rposition(|act| asks(shelf, act, id));
    let laws = shelf.loaded.iter().filter(|package| classifies(package));
    let gone: Vec<(usize, usize, &Value)> = laws.filter_map(|law| {
        let gave = acts.iter().rposition(|act| [act.content["type"] == law["types"][0]["id"], given(shelf, act, id)] == [true, true]);
        let back = acts.iter().rposition(|act| [about(act, ACTIVATION, text(&law["id"])), !deactivates(act)] == [true, true]);
        gave.map(|gave| (gave, back.unwrap_or_default(), law))
    }).collect();
    let removes = |place: usize, act: &Act| {
        let own = [about(act, DISMISSAL, id), about(act, ACTIVATION, id)].contains(&true);
        let later = asked.is_none_or(|asked| place > asked);
        let law = gone.iter().any(|(gave, back, law)| {
            let off = [about(act, ACTIVATION, text(&law["id"])), deactivates(act), place > *back] == [true; 3];
            [place > *gave, [act.content["type"] == law["types"][0]["id"], off].contains(&true)] == [true, true]
        });
        [law, [own, later] == [true, true]].contains(&true)
    };
    acts.iter().enumerate().filter(|(place, act)| removes(*place, act)).map(|(_, act)| act.identity.as_str()).collect()
}

/// Whether the last word about a package is a dismissal. A later classification or activation opens the question again.
// [impl->feat~C-1451~1]
fn dismissed(shelf: &Shelf, acts: &[&Act], id: &str) -> bool {
    let last = acts.iter().rev().find(|act| [given(shelf, act, id), about(act, DISMISSAL, id), about(act, ACTIVATION, id)].contains(&true));
    last.is_some_and(|act| act.content["type"] == DISMISSAL)
}

/// A package that somebody has to activate or dismiss, the classifications in force that lead to it, and the acts that
/// cannot take it away without an attested approval.
pub struct Pending<'a> {
    pub package: &'a str,
    classifications: Vec<&'a str>,
    withheld: Vec<&'a str>,
}

/// Every activation that waits for somebody, before an act entered the default branch. Without an act, the ones of now.
// [impl->feat~C-1278~1] [impl->feat~C-1450~1] [impl->feat~C-1451~1]
pub fn waiting<'a>(record: &'a Record, shelf: &'a Shelf, before: Option<&Act>) -> Vec<Pending<'a>> {
    let active = among(shelf, &chosen(record, before));
    let acts = approved(record, before);
    let current = in_force(&acts, &active);
    let first = current.iter().map(|(_, act)| *act);
    let mut names: Vec<&str> = Vec::new();
    for act in first.chain(acts.iter().copied()) {
        let classes = shelf.loaded.iter().flat_map(|law| law["regulatory_classes"].as_array().into_iter().flatten());
        let class = classes.filter(|class| class["id"] == act.content[CLASS]);
        let led = class.flat_map(|class| class["pending_activations"].as_array().into_iter().flatten());
        let named = [&act.content["package"]].into_iter().filter(|_| act.content["type"] == ACTIVATION);
        for id in led.chain(named).map(text) {
            if !names.contains(&id) {
                names.push(id);
            }
        }
    }
    let absent = names.into_iter().filter(|id| !active.iter().any(|package| package["id"] == *id));
    absent.filter_map(|id| {
        let leading = current.iter().filter(|(_, act)| given(shelf, act, id)).map(|(_, act)| act.identity.as_str());
        let leading: Vec<&str> = leading.collect();
        let kept = regulated(shelf, id);
        let open = [!leading.is_empty(), !dismissed(shelf, &acts, id)] == [true, true];
        let withheld = if kept { withheld(shelf, &acts, id) } else { Vec::new() };
        let one = Pending { package: id, classifications: leading, withheld };
        [kept, open].contains(&true).then_some(one)
    }).collect()
}

/// The activations that wait, as an answer shows them, with the version that this executable has of each package.
// [impl->feat~C-1278~1] [impl->feat~C-1450~1]
pub fn shown(found: &[Pending], shelf: &Shelf) -> Value {
    let one = |one: &Pending| {
        let version = shelf.loaded.iter().find(|held| held["id"] == one.package).map(|held| held["version"].clone());
        object(&[
            ("package", one.package.into()),
            ("version", version.into()),
            ("classifications", one.classifications.clone().into()),
            ("withheld_acts", one.withheld.clone().into()),
        ])
    };
    found.iter().map(one).collect()
}

/// The merged acts that dismiss an activation, and whether each one is approved. If the package is one of a legislation on
/// regulated products, an approval that is not attested does not approve it.
// [impl->feat~C-1451~1] [impl->feat~C-1370~1]
pub fn dismissals(record: &Record, shelf: &Shelf) -> Vec<Value> {
    let all = approved(record, None).into_iter().filter(|act| act.content["type"] == DISMISSAL);
    let one = |act: &Act| {
        object(&[
            ("act", act.identity.clone().into()),
            ("package", act.content["package"].clone()),
            ("reason", act.content["reason"].clone()),
            ("approved", (!regulated(shelf, text(&act.content["package"]))).into()),
        ])
    };
    all.map(one).collect()
}

/// The reason not to admit an act that dismisses an activation that does not wait for anybody.
// [impl->feat~C-1451~1]
pub fn refusal(record: &Record, shelf: &Shelf) -> Option<Value> {
    let mut asked = record.acts.iter().filter(|act| act.content["type"] == DISMISSAL);
    let lost = asked.find(|act| !waiting(record, shelf, Some(act)).iter().any(|one| act.content["package"] == one.package));
    lost.map(|act| object(&[
        ("code", "activation_not_pending".into()),
        ("act", act.identity.clone().into()),
        ("package", act.content["package"].clone()),
    ]))
}

/// The acts whose review needs an attested approval: the last product description, and the last classification under each
/// legislation on regulated products. No approval of this version is attested.
// [impl->feat~C-1475~1] [impl->feat~C-1476~1]
pub fn unattested(record: &Record, shelf: &Shelf) -> Vec<Value> {
    let laws = shelf.loaded.iter().filter(|package| package["regulated_product_legislation"] == true);
    let kinds = [PRODUCT].into_iter().chain(laws.map(|law| text(&law["types"][0]["id"])));
    let acts = approved(record, None);
    let last = kinds.filter_map(|kind| acts.iter().rev().find(|act| act.content["type"] == kind));
    last.map(|act| object(&[("act", act.identity.clone().into()), ("type", act.content["type"].clone())])).collect()
}
