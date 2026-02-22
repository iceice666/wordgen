use std::env;

// Building blocks for plausible-sounding words
const ONSETS: &[&str] = &[
    "b", "bl", "br", "c", "ch", "cl", "cr", "d", "dr", "f", "fl", "fr", "g", "gl", "gr", "h",
    "j", "k", "kl", "kn", "kr", "l", "m", "n", "p", "pl", "pr", "qu", "r", "s", "sc", "sk",
    "sl", "sm", "sn", "sp", "st", "str", "sw", "t", "th", "tr", "tw", "v", "w", "wh", "y", "z",
];

const NUCLEI: &[&str] = &[
    "a", "ai", "au", "aw", "ay", "e", "ea", "ee", "ei", "eu", "ew", "ey", "i", "ie", "o", "oa",
    "oe", "oi", "oo", "ou", "ow", "oy", "u", "ue", "ui", "uy",
];

const CODAS: &[&str] = &[
    "", "", "", "", "", "", "", "", "", "", // ~40% open syllables
    "b", "ch", "ck", "d", "f", "g", "k", "l", "ld", "ll", "lm", "lp", "lt", "m",
    "mp", "n", "nd", "ng", "nk", "nt", "p", "r", "rd", "rk", "rm", "rn",
    "rt", "s", "sh", "sk", "ss", "st", "t", "th", "x",
];

fn random_u64(state: &mut u64) -> u64 {
    // xorshift64 — no external deps needed
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

fn pick<'a>(slice: &[&'a str], state: &mut u64) -> &'a str {
    slice[random_u64(state) as usize % slice.len()]
}

fn syllable(state: &mut u64) -> String {
    let onset = pick(ONSETS, state);
    let nucleus = pick(NUCLEI, state);
    let coda = pick(CODAS, state);
    format!("{onset}{nucleus}{coda}")
}

fn word(syllables: usize, state: &mut u64) -> String {
    (0..syllables).map(|_| syllable(state)).collect()
}

fn seed() -> u64 {
    // Mix time + pointer address for a cheap seed without dependencies
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos() as u64;
    let p = &t as *const u64 as u64;
    t.wrapping_mul(6364136223846793005).wrapping_add(p ^ 0xdeadbeef_cafebabe)
}

fn print_help() {
    eprintln!("wordgen — random pronounceable word generator");
    eprintln!();
    eprintln!("USAGE:");
    eprintln!("  wordgen [COUNT] [SYLLABLES]");
    eprintln!();
    eprintln!("ARGS:");
    eprintln!("  COUNT      Number of words to generate  (default: 10)");
    eprintln!("  SYLLABLES  Exact syllable count per word (default: 2, range: 1-8)");
    eprintln!();
    eprintln!("EXAMPLES:");
    eprintln!("  wordgen          # 10 words, 2 syllables each");
    eprintln!("  wordgen 5        # 5 words, 2 syllables each");
    eprintln!("  wordgen 20 3     # 20 words, 3 syllables each");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        print_help();
        return;
    }

    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return;
    }

    let count: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(10);
    let syllables: usize = args
        .get(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(2)
        .clamp(1, 8);

    let mut state = seed();
    for _ in 0..16 {
        random_u64(&mut state);
    }

    for _ in 0..count {
        println!("{}", word(syllables, &mut state));
    }
}
