//! Discovers `src/days/dayNN.rs` and generates the module list + registry,
//! so adding a day never requires editing any other file.
use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=src/days");
    let dir = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("src/days");

    let mut days: Vec<u8> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| {
            let name = e.ok()?.file_name().into_string().ok()?;
            let n = name.strip_prefix("day")?.strip_suffix(".rs")?;
            (n.len() == 2).then(|| n.parse().ok()).flatten()
        })
        .collect();
    days.sort_unstable();

    let mut out = String::new();
    for d in &days {
        out += &format!(
            "#[path = {:?}]\npub mod day{d:02};\n",
            dir.join(format!("day{d:02}.rs"))
        );
    }
    out += "\npub const DAYS: &[crate::Day] = &[\n";
    for d in &days {
        out += &format!(
            "    crate::Day {{ day: {d}, part1: day{d:02}::part1, part2: day{d:02}::part2 }},\n"
        );
    }
    out += "];\n";

    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("days.rs"), out).unwrap();
}
