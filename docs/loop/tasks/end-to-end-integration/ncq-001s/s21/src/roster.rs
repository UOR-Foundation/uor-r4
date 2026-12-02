//! Immutable S21 source/value roster; full data declared before any native training.
pub const TRAIN: usize = 18;
pub const DEV: usize = 6;
pub const TOTAL: usize = 30;
pub const ACTORS: [&str; 60] = [
    "Adela",
    "Alaric",
    "Amaranth",
    "Ambrose",
    "Annika",
    "Anselm",
    "Aurelia",
    "Avalon",
    "Bastian",
    "Bellamy",
    "Brielle",
    "Callahan",
    "Calliope",
    "Carmela",
    "Celina",
    "Cillian",
    "Cordelia",
    "Corwin",
    "Damaris",
    "Daphnia",
    "Delphine",
    "Demetrius",
    "Elodie",
    "Emmeline",
    "Emrys",
    "Eudora",
    "Evelina",
    "Evren",
    "Fintan",
    "Fiora",
    "Galen",
    "Gianna",
    "Hadrian",
    "Halcyon",
    "Ilaria",
    "Isadora",
    "Kallista",
    "Kellan",
    "Keziah",
    "Leandra",
    "Liora",
    "Lucinda",
    "Lysander",
    "Marceline",
    "Marlowe",
    "Melina",
    "Merrick",
    "Mireille",
    "Morwenna",
    "Octavia",
    "Odessa",
    "Orla",
    "Orion",
    "Paloma",
    "Persephone",
    "Rafaelina",
    "Rosalind",
    "Seraphina",
    "Sienna",
    "Soleil",
];
pub const VALUES: [&str; 60] = [
    "arrow",
    "balloon",
    "barrel",
    "baseball",
    "beach",
    "bicycle",
    "bookshelf",
    "branch",
    "bridge",
    "bucket",
    "cabinet",
    "castle",
    "chair",
    "cloth",
    "coat",
    "computer",
    "crane",
    "crystal",
    "dinosaur",
    "dish",
    "dolphin",
    "door",
    "drawer",
    "dress",
    "earth",
    "fence",
    "field",
    "finger",
    "fire",
    "flag",
    "forest",
    "fountain",
    "frame",
    "fridge",
    "gate",
    "glass",
    "gold",
    "goose",
    "grass",
    "hill",
    "hook",
    "horse",
    "hospital",
    "house",
    "island",
    "jar",
    "jewelry",
    "kite",
    "ladder",
    "lake",
    "lamp",
    "leaf",
    "library",
    "light",
    "lion",
    "log",
    "magnet",
    "mailbox",
    "market",
    "meadow",
];
pub fn split(i: usize) -> &'static str {
    if i < TRAIN {
        "train"
    } else if i < TRAIN + DEV {
        "dev"
    } else {
        "test"
    }
}
pub fn passage(i: usize, reversed: bool) -> String {
    let f = |side: usize| {
        format!(
            "{} carried the {}.",
            ACTORS[2 * i + side],
            VALUES[2 * i + side]
        )
    };
    if reversed {
        format!("{} {}", f(1), f(0))
    } else {
        format!("{} {}", f(0), f(1))
    }
}
pub fn text(i: usize, side: usize, reversed: bool) -> String {
    format!(
        "{} What did {} carry?",
        passage(i, reversed),
        ACTORS[2 * i + side]
    )
}
