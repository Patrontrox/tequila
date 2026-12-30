//! The programs of ours that gather light with rays walk a query's candidates in loops of their own. Each has to end in the time a driver allows:
//! one of them had the console's 0xffffffff for an end, which is none, and a ray that met very many candidates could cost the card.
//! After LarpCity #1674 and #1725 (GPL-3.0-or-later).
use std::path::Path;

const PROGRAMS: [(&str, usize); 7] = [
    ("replace/3592426e3e9142d8", 8),
    ("replace/36f04a4ed0ad1d9b", 4),
    ("native/36f04a4ed0ad1d9b", 4),
    ("replace/3d121c93c7f9a057", 2),
    ("replace/a74a0746279f960d", 3),
    ("replace/aeb93e0888250bd3", 3),
    ("replace/b58eb3ca6ee46427", 8),
];

#[test]
fn every_candidate_loop_ends() {
    for (name, loops) in PROGRAMS {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../shaders/{name}.compute.hlsl"));
        let source = std::fs::read_to_string(file).unwrap();
        let lines: Vec<&str> = source.lines().map(str::trim).collect();
        let mut found = 0;
        for (at, _) in lines.iter().enumerate().filter(|(_, l)| !l.starts_with("//") && l.contains(".Proceed()")) {
            found += 1;
            let counted = at
                + lines[at..]
                    .iter()
                    .position(|l| l.split_once(" = ").is_some_and(|(n, sum)| n.ends_with("_count") && sum == format!("{n} + 1u;")))
                    .expect("the loop's count");
            let count = lines[counted].split_once(" = ").unwrap().0;
            let test = lines[counted + 1];
            assert!(test == format!("if ({count} > 65534u)") || test == format!("if (!({count} < 65535u))"), "{name}: {test}");
            let block: Vec<&str> = lines[counted + 2..].iter().copied().take_while(|l| *l != "}").collect();
            assert!(block.iter().any(|l| l.ends_with(".Abort();")) && block.last() == Some(&"break;"), "{name}: {block:?}");
        }
        assert_eq!(found, loops, "{name}");
    }
}
