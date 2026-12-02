//! Fixed S22 corpus. Consecutive entries make one two-fact article.
//! Source-order reversal permutes the sentences; actor/value correspondence stays fixed.

pub const TRAIN: usize = 4;
pub const DEV: usize = 4;
pub const TOTAL: usize = 14;

pub const ACTORS: [&str; 2 * TOTAL] = [
    "Marie", "Neil", "Juno", "Trudy", "Samson", "Dayton", "Wilma", "Aidan", "Nathan", "Truman",
    "Brett", "Erica", "Anders", "Joyce", "Liam", "Corin", "Oscar", "Burke", "Cedric", "Dallas",
    "Mavis", "Livio", "Danilo", "Kyle", "Jude", "Jean", "Pierce", "Corby",
];
pub const VALUES: [&str; 2 * TOTAL] = [
    "wallet",
    "bookcase",
    "shield",
    "faucet",
    "skirt",
    "mushroom",
    "jug",
    "mop",
    "rod",
    "penny",
    "kayak",
    "nail",
    "celery",
    "cane",
    "chain",
    "root",
    "bulb",
    "seal",
    "cardboard",
    "veil",
    "squash",
    "wire",
    "hoop",
    "alarm",
    "pole",
    "telephone",
    "blouse",
    "boots",
];

pub fn split(article: usize) -> &'static str {
    if article < TRAIN {
        "train"
    } else if article < TRAIN + DEV {
        "dev"
    } else {
        "test"
    }
}

pub fn passage(article: usize, reversed: bool) -> String {
    let first = article * 2 + usize::from(reversed);
    let second = article * 2 + usize::from(!reversed);
    format!(
        "{} carried the {}. {} carried the {}.",
        ACTORS[first], VALUES[first], ACTORS[second], VALUES[second]
    )
}

pub fn text(article: usize, side: usize, reversed: bool) -> String {
    format!(
        "{} What did {} carry?",
        passage(article, reversed),
        ACTORS[2 * article + side]
    )
}
