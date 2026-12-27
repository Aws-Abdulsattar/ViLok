use std::env;
use std::io::Cursor;
use std::process::Command;
use std::time::{Duration, Instant};

use vilok::budget::Budgets;
use vilok::engine;

struct Workload {
    name: &'static str,
    category: &'static str,
    experimental: bool,
    input_size: usize,
    source: &'static str,
    expected_output: &'static str,
}

struct Stats {
    median_ms: f64,
    p95_ms: f64,
}

fn compute_stats(mut durations: Vec<Duration>) -> Stats {
    durations.sort();
    let samples_ms: Vec<f64> = durations
        .iter()
        .map(|d| d.as_secs_f64() * 1000.0)
        .collect();
    let n = samples_ms.len();
    let median_ms = if n % 2 == 1 {
        samples_ms[n / 2]
    } else {
        (samples_ms[n / 2 - 1] + samples_ms[n / 2]) / 2.0
    };
    let p95_idx = ((n as f64) * 0.95).ceil() as usize;
    let p95_ms = samples_ms[p95_idx.saturating_sub(1).min(n - 1)];
    Stats { median_ms, p95_ms }
}

fn command_output(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".to_string())
}

fn bench_phase<F>(
    warmup: usize,
    samples: usize,
    expected: &str,
    mut op: F,
) -> Result<Stats, String>
where
    F: FnMut() -> Result<String, String>,
{
    for i in 0..warmup {
        let out = op().map_err(|e| format!("warmup {i} failed: {e}"))?;
        if out != expected {
            return Err(format!(
                "warmup {i} output mismatch: got {out:?}, expected {expected:?}"
            ));
        }
    }

    let mut timings = Vec::with_capacity(samples);
    for i in 0..samples {
        let start = Instant::now();
        let out = op().map_err(|e| format!("sample {i} failed: {e}"))?;
        let elapsed = start.elapsed();

        if out != expected {
            return Err(format!(
                "sample {i} output mismatch: got {out:?}, expected {expected:?}"
            ));
        }
        timings.push(elapsed);
    }

    Ok(compute_stats(timings))
}

fn run_checked_program(source: &str, budgets: &Budgets) -> Result<String, String> {
    let program = engine::check_with_budgets(source, budgets)?;
    let mut input = Cursor::new(Vec::<u8>::new());
    let mut output = Vec::<u8>::new();
    program.run_with_budgets(&mut input, &mut output, budgets)?;
    Ok(String::from_utf8_lossy(&output)
        .replace("\r\n", "\n")
        .trim()
        .to_string())
}

fn main() {
    let warmup: usize = env::var("VILOK_BENCH_WARMUP")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(5);
    let samples: usize = env::var("VILOK_BENCH_SAMPLES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(30);
    let json_mode = env::args().any(|a| a == "--json");

    let budgets = Budgets::default();
    let commit = command_output("git", &["rev-parse", "HEAD"]);
    let rustc_version = command_output("rustc", &["--version"]);
    let os_arch = format!("{}-{}", env::consts::OS, env::consts::ARCH);
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };

    let workloads = [
        Workload {
            name: "arithmetic",
            category: "arithmetic",
            experimental: false,
            input_size: 200,
            source: "set total to 0\nset price to 19.99\nrepeat each i from 1 to 200\n    set line to price * i\n    set rounded to round line to 2 places\n    set total to total + rounded\nend repeat\nshow total\n",
            expected_output: "401799",
        },
        Workload {
            name: "loops",
            category: "loops",
            experimental: false,
            input_size: 200,
            source: "set acc to 0\nrepeat each i from 1 to 200\n    if i is 100\n        continue\n    end if\n    if i > 150\n        break\n    end if\n    set acc to acc + i\nend repeat\nshow acc\n",
            expected_output: "11225",
        },
        Workload {
            name: "lists",
            category: "lists",
            experimental: false,
            input_size: 50,
            source: "set items to list of 1, 2, 3, 4, 5\nrepeat each i from 6 to 50\n    add i to items\nend repeat\nreplace item 2 of items with 20\nset total to 0\nfor each x in items\n    set total to total + x\nend for\nshow total\n",
            expected_output: "1293",
        },
        Workload {
            name: "records",
            category: "records",
            experimental: false,
            input_size: 50,
            source: "set product to record\n    name: \"Notebook\"\n    quantity: 12\n    unit_price: 2.50\nend record\nrepeat each i from 1 to 50\n    set quantity of product to quantity of product + 1\nend repeat\nset value to (quantity of product) * (unit_price of product)\nshow value\n",
            expected_output: "155",
        },
        Workload {
            name: "text_ops",
            category: "text",
            experimental: false,
            input_size: 5,
            source: "set files to list of \"Beach.JPG\", \"notes.txt\", \"cat.png\", \"Budget.TXT\", \"song.mp3\"\nset matches to 0\nfor each file in files\n    set lower to lowercase of file\n    if lower ends with \".jpg\" or lower ends with \".png\"\n        set matches to matches + 1\n    end if\nend for\nshow matches\n",
            expected_output: "2",
        },
        Workload {
            name: "mixed_realistic",
            category: "mixed",
            experimental: false,
            input_size: 5,
            source: "set files to list of \"Beach.JPG\", \"notes.txt\", \"cat.png\", \"Budget.TXT\", \"song.mp3\"\nset summary to record\n    pictures: 0\n    documents: 0\n    other: 0\nend record\nfor each file in files\n    set lower to lowercase of file\n    if lower ends with \".jpg\" or lower ends with \".png\"\n        set pictures of summary to pictures of summary + 1\n    otherwise\n        if lower ends with \".txt\"\n            set documents of summary to documents of summary + 1\n        otherwise\n            set other of summary to other of summary + 1\n        end if\n    end if\nend for\nshow pictures of summary\nshow documents of summary\nshow other of summary\n",
            expected_output: "2\n2\n1",
        },
    ];

    if json_mode {
        println!("{{");
        println!("  \"commit\": \"{commit}\",");
        println!("  \"rustc\": \"{rustc_version}\",");
        println!("  \"os_arch\": \"{os_arch}\",");
        println!("  \"profile\": \"{profile}\",");
        println!("  \"warmup\": {warmup},");
        println!("  \"samples\": {samples},");
        println!("  \"results\": [");
    } else {
        println!("commit={commit} rustc=\"{rustc_version}\" os_arch={os_arch} profile={profile} warmup={warmup} samples={samples}");
        println!(
            "{:<18} {:<12} {:<6} {:<6} {:>12} {:>12} {:>12} {:>12}",
            "workload",
            "category",
            "exp",
            "size",
            "check_med_ms",
            "check_p95_ms",
            "run_med_ms",
            "run_p95_ms"
        );
    }

    for (idx, w) in workloads.iter().enumerate() {
        let check_stats = bench_phase(warmup, samples, "ok", || {
            engine::check_with_budgets(w.source, &budgets).map(|_| "ok".to_string())
        })
        .unwrap_or_else(|e| panic!("check benchmark failed for {}: {e}", w.name));

        let run_stats = bench_phase(warmup, samples, w.expected_output, || {
            run_checked_program(w.source, &budgets)
        })
        .unwrap_or_else(|e| panic!("run benchmark failed for {}: {e}", w.name));

        if json_mode {
            let comma = if idx + 1 < workloads.len() { "," } else { "" };
            println!(
                "    {{\"name\": \"{}\", \"category\": \"{}\", \"experimental\": {}, \"input_size\": {}, \"check_median_ms\": {:.4}, \"check_p95_ms\": {:.4}, \"run_median_ms\": {:.4}, \"run_p95_ms\": {:.4}}}{}",
                w.name,
                w.category,
                w.experimental,
                w.input_size,
                check_stats.median_ms,
                check_stats.p95_ms,
                run_stats.median_ms,
                run_stats.p95_ms,
                comma
            );
        } else {
            println!(
                "{:<18} {:<12} {:<6} {:<6} {:>12.4} {:>12.4} {:>12.4} {:>12.4}",
                w.name,
                w.category,
                w.experimental,
                w.input_size,
                check_stats.median_ms,
                check_stats.p95_ms,
                run_stats.median_ms,
                run_stats.p95_ms
            );
        }
    }

    if json_mode {
        println!("  ]");
        println!("}}");
    }
}
