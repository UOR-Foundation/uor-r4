//! S25: fixed S21 TRAIN actor names sharing the final BPE token.
//! Both value assignments and source orders crossed; original V4 unchanged.
pub const ARTICLES: usize = 7;
pub const ACTORS: [&str; 14] = [
    "Adela", "Annika", "Aurelia", "Cordelia", "Callahan", "Fintan", "Avalon", "Halcyon", "Bastian",
    "Cillian", "Celina", "Evelina", "Delphine", "Emmeline",
];
pub const VALUES: [&str; 14] = [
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
];
pub fn passage(i: usize, reversed: bool, swapped: bool) -> String {
    let fact = |side: usize| {
        format!(
            "{} carried the {}.",
            ACTORS[2 * i + side],
            VALUES[2 * i + (side ^ usize::from(swapped))]
        )
    };
    if reversed {
        format!("{} {}", fact(1), fact(0))
    } else {
        format!("{} {}", fact(0), fact(1))
    }
}
pub fn text(i: usize, side: usize, reversed: bool, swapped: bool) -> String {
    format!(
        "{} What did {} carry?",
        passage(i, reversed, swapped),
        ACTORS[2 * i + side]
    )
}
