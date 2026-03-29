//! CKB-VM Performance Benchmark Suite
//!
//! Runs execution-mode, memory-backend, and cost-model benchmarks via Criterion,
//! then generates a human-readable Markdown report.

use std::fmt::Write as FmtWrite;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use criterion::{Criterion, criterion_group, criterion_main};

use ckb_vm::cost_model::estimate_cycles;
use ckb_vm::machine::trace::TraceMachine;
use ckb_vm::machine::VERSION2;
use ckb_vm::{
    Bytes, DefaultCoreMachine, DefaultMachineRunner, FlatMemory, RustDefaultMachineBuilder,
    SparseMemory, SupportMachine, ISA_A, ISA_B, ISA_IMC, ISA_MOP,
};

#[cfg(has_asm)]
use ckb_vm::machine::asm::{AsmCoreMachine, AsmDefaultMachineBuilder, AsmMachine};

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

const ISA: u8 = ISA_IMC | ISA_B | ISA_A | ISA_MOP;

const PROGRAMS: &[(&str, &str)] = &[
    ("simple64", "tests/programs/simple64"),
    ("trace64", "tests/programs/trace64"),
];

// ---------------------------------------------------------------------------
// Machine builders
// ---------------------------------------------------------------------------

#[cfg(has_asm)]
fn run_asm(program_bytes: &Bytes) -> (i8, u64, Duration) {
    let asm_core = AsmCoreMachine::new(ISA, VERSION2, u64::MAX);
    let core = AsmDefaultMachineBuilder::new(asm_core)
        .instruction_cycle_func(Box::new(estimate_cycles))
        .build();
    let mut machine = AsmMachine::new(core);
    machine
        .load_program(program_bytes, [Ok("main".into())].into_iter())
        .unwrap();

    let start = Instant::now();
    let exit = machine.run().unwrap();
    let elapsed = start.elapsed();
    let cycles = machine.machine.cycles();
    (exit, cycles, elapsed)
}

fn run_interp_sparse(program_bytes: &Bytes) -> (i8, u64, Duration) {
    let core_machine = DefaultCoreMachine::<u64, SparseMemory<u64>>::new(
        ISA, VERSION2, u64::MAX,
    );
    let default_machine =
        RustDefaultMachineBuilder::new(core_machine)
            .instruction_cycle_func(Box::new(estimate_cycles))
            .build();
    let mut machine = TraceMachine::new(default_machine);
    machine
        .load_program(program_bytes, [Ok("main".into())].into_iter())
        .unwrap();

    let start = Instant::now();
    let exit = machine.run().unwrap();
    let elapsed = start.elapsed();
    let cycles = machine.machine.cycles();
    (exit, cycles, elapsed)
}

fn run_interp_flat(program_bytes: &Bytes) -> (i8, u64, Duration) {
    let core_machine = DefaultCoreMachine::<u64, FlatMemory<u64>>::new(
        ISA, VERSION2, u64::MAX,
    );
    let default_machine =
        RustDefaultMachineBuilder::new(core_machine)
            .instruction_cycle_func(Box::new(estimate_cycles))
            .build();
    let mut machine = TraceMachine::new(default_machine);
    machine
        .load_program(program_bytes, [Ok("main".into())].into_iter())
        .unwrap();

    let start = Instant::now();
    let exit = machine.run().unwrap();
    let elapsed = start.elapsed();
    let cycles = machine.machine.cycles();
    (exit, cycles, elapsed)
}

// ---------------------------------------------------------------------------
// Criterion benchmarks
// ---------------------------------------------------------------------------

fn execution_mode_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("execution_mode");

    for &(name, path) in PROGRAMS {
        let buffer: Bytes = fs::read(path)
            .unwrap_or_else(|e| panic!("Failed to read {}: {}", path, e))
            .into();

        #[cfg(has_asm)]
        {
            let buf = buffer.clone();
            group.bench_function(format!("{}/asm", name), |b| {
                b.iter(|| {
                    let asm_core = AsmCoreMachine::new(ISA, VERSION2, u64::MAX);
                    let core = AsmDefaultMachineBuilder::new(asm_core)
                        .instruction_cycle_func(Box::new(estimate_cycles))
                        .build();
                    let mut machine = AsmMachine::new(core);
                    machine
                        .load_program(&buf, [Ok("main".into())].into_iter())
                        .unwrap();
                    machine.run().unwrap();
                });
            });
        }

        {
            let buf = buffer.clone();
            group.bench_function(format!("{}/interp64_sparse", name), |b| {
                b.iter(|| {
                    let core_machine =
                        DefaultCoreMachine::<u64, SparseMemory<u64>>::new(
                            ISA, VERSION2, u64::MAX,
                        );
                    let dm = RustDefaultMachineBuilder::new(core_machine)
                        .instruction_cycle_func(Box::new(estimate_cycles))
                        .build();
                    let mut machine = TraceMachine::new(dm);
                    machine
                        .load_program(&buf, [Ok("main".into())].into_iter())
                        .unwrap();
                    machine.run().unwrap();
                });
            });
        }

        {
            let buf = buffer.clone();
            group.bench_function(format!("{}/interp64_flat", name), |b| {
                b.iter(|| {
                    let core_machine =
                        DefaultCoreMachine::<u64, FlatMemory<u64>>::new(
                            ISA, VERSION2, u64::MAX,
                        );
                    let dm = RustDefaultMachineBuilder::new(core_machine)
                        .instruction_cycle_func(Box::new(estimate_cycles))
                        .build();
                    let mut machine = TraceMachine::new(dm);
                    machine
                        .load_program(&buf, [Ok("main".into())].into_iter())
                        .unwrap();
                    machine.run().unwrap();
                });
            });
        }
    }

    group.finish();
}

fn memory_backend_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_backend");

    for &(name, path) in PROGRAMS {
        let buffer: Bytes = fs::read(path)
            .unwrap_or_else(|e| panic!("Failed to read {}: {}", path, e))
            .into();

        {
            let buf = buffer.clone();
            group.bench_function(format!("{}/flat", name), |b| {
                b.iter(|| {
                    let core_machine =
                        DefaultCoreMachine::<u64, FlatMemory<u64>>::new(
                            ISA, VERSION2, u64::MAX,
                        );
                    let dm = RustDefaultMachineBuilder::new(core_machine)
                        .instruction_cycle_func(Box::new(estimate_cycles))
                        .build();
                    let mut machine = TraceMachine::new(dm);
                    machine
                        .load_program(&buf, [Ok("main".into())].into_iter())
                        .unwrap();
                    machine.run().unwrap();
                });
            });
        }

        {
            let buf = buffer.clone();
            group.bench_function(format!("{}/sparse", name), |b| {
                b.iter(|| {
                    let core_machine =
                        DefaultCoreMachine::<u64, SparseMemory<u64>>::new(
                            ISA, VERSION2, u64::MAX,
                        );
                    let dm = RustDefaultMachineBuilder::new(core_machine)
                        .instruction_cycle_func(Box::new(estimate_cycles))
                        .build();
                    let mut machine = TraceMachine::new(dm);
                    machine
                        .load_program(&buf, [Ok("main".into())].into_iter())
                        .unwrap();
                    machine.run().unwrap();
                });
            });
        }
    }

    group.finish();
}

// ---------------------------------------------------------------------------
// Report generation
// ---------------------------------------------------------------------------

struct RunResult {
    program: String,
    mode: String,
    wall_time: Duration,
    cycles: u64,
    exit_code: i8,
}

impl RunResult {
    fn throughput_cycles_per_us(&self) -> f64 {
        let us = self.wall_time.as_secs_f64() * 1_000_000.0;
        if us < 0.001 {
            0.0
        } else {
            self.cycles as f64 / us
        }
    }
}

fn format_duration(d: Duration) -> String {
    let us = d.as_secs_f64() * 1_000_000.0;
    if us < 1000.0 {
        format!("{:.1} us", us)
    } else if us < 1_000_000.0 {
        format!("{:.2} ms", us / 1000.0)
    } else {
        format!("{:.3} s", us / 1_000_000.0)
    }
}

fn collect_results() -> Vec<RunResult> {
    let mut results = Vec::new();

    for &(name, path) in PROGRAMS {
        let buffer: Bytes = fs::read(path)
            .unwrap_or_else(|e| panic!("Failed to read {}: {}", path, e))
            .into();

        // Warm up and then measure (take median of 5 runs)
        let measure = |run_fn: &dyn Fn(&Bytes) -> (i8, u64, Duration)| -> (i8, u64, Duration) {
            // Warmup
            let _ = run_fn(&buffer);

            let mut timings: Vec<(i8, u64, Duration)> = (0..5).map(|_| run_fn(&buffer)).collect();
            timings.sort_by_key(|t| t.2);
            timings[2].clone()
        };

        #[cfg(has_asm)]
        {
            let (exit, cycles, wall) = measure(&run_asm);
            results.push(RunResult {
                program: name.to_string(),
                mode: "ASM".to_string(),
                wall_time: wall,
                cycles,
                exit_code: exit,
            });
        }

        {
            let (exit, cycles, wall) = measure(&run_interp_sparse);
            results.push(RunResult {
                program: name.to_string(),
                mode: "Interp64-Sparse".to_string(),
                wall_time: wall,
                cycles,
                exit_code: exit,
            });
        }

        {
            let (exit, cycles, wall) = measure(&run_interp_flat);
            results.push(RunResult {
                program: name.to_string(),
                mode: "Interp64-Flat".to_string(),
                wall_time: wall,
                cycles,
                exit_code: exit,
            });
        }
    }

    results
}

fn system_info() -> (String, String, String, String) {
    let hostname = fs::read_to_string("/etc/hostname")
        .unwrap_or_else(|_| "unknown".into())
        .trim()
        .to_string();

    let arch = std::env::consts::ARCH.to_string();

    let cpu = fs::read_to_string("/proc/cpuinfo")
        .unwrap_or_default()
        .lines()
        .find(|l| l.starts_with("model name"))
        .map(|l| l.split(':').nth(1).unwrap_or("unknown").trim().to_string())
        .unwrap_or_else(|| "unknown".into());

    let rustc = std::process::Command::new("rustc")
        .arg("--version")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".into());

    (hostname, arch, cpu, rustc)
}

fn generate_report(results: &[RunResult]) -> String {
    let (hostname, arch, cpu, rustc) = system_info();
    let timestamp = chrono::Local::now().to_rfc3339();

    let mut report = String::with_capacity(4096);

    writeln!(report, "# CKB-VM Performance Benchmark Report").unwrap();
    writeln!(report).unwrap();
    writeln!(report, "**Date:** {}", timestamp).unwrap();
    writeln!(report, "**Host:** {} -- {}", hostname, arch).unwrap();
    writeln!(report, "**CPU:** {}", cpu).unwrap();
    writeln!(report, "**Rust:** {}", rustc).unwrap();
    writeln!(report).unwrap();

    // ---- Section 1: Execution Mode Comparison ----
    writeln!(report, "## 1. Execution Mode Comparison").unwrap();
    writeln!(report).unwrap();
    writeln!(
        report,
        "| Program | Mode | Wall Time | Cycles | Throughput (cycles/us) | vs ASM |"
    )
    .unwrap();
    writeln!(
        report,
        "|---------|------|-----------|--------|----------------------|--------|"
    )
    .unwrap();

    for &(prog_name, _) in PROGRAMS {
        let prog_results: Vec<&RunResult> =
            results.iter().filter(|r| r.program == prog_name).collect();

        // Find ASM baseline time (if available)
        let asm_time: Option<Duration> = prog_results
            .iter()
            .find(|r| r.mode == "ASM")
            .map(|r| r.wall_time);

        for r in &prog_results {
            let vs_asm = match asm_time {
                Some(baseline) if r.mode == "ASM" => "baseline".to_string(),
                Some(baseline) => {
                    let pct =
                        ((r.wall_time.as_secs_f64() / baseline.as_secs_f64()) - 1.0) * 100.0;
                    format!("{:+.1}%", pct)
                }
                None if r.mode == prog_results[0].mode => "baseline".to_string(),
                None => {
                    let base = prog_results[0].wall_time;
                    let pct =
                        ((r.wall_time.as_secs_f64() / base.as_secs_f64()) - 1.0) * 100.0;
                    format!("{:+.1}%", pct)
                }
            };

            writeln!(
                report,
                "| {} | {} | {} | {} | {:.1} | {} |",
                r.program,
                r.mode,
                format_duration(r.wall_time),
                r.cycles,
                r.throughput_cycles_per_us(),
                vs_asm,
            )
            .unwrap();
        }
    }

    writeln!(report).unwrap();

    // ---- Section 2: Memory Backend Comparison ----
    writeln!(report, "## 2. Memory Backend Comparison").unwrap();
    writeln!(report).unwrap();
    writeln!(
        report,
        "| Program | Backend | Wall Time | Cycles | Delta vs Flat |"
    )
    .unwrap();
    writeln!(
        report,
        "|---------|---------|-----------|--------|---------------|"
    )
    .unwrap();

    for &(prog_name, _) in PROGRAMS {
        let flat = results
            .iter()
            .find(|r| r.program == prog_name && r.mode == "Interp64-Flat");
        let sparse = results
            .iter()
            .find(|r| r.program == prog_name && r.mode == "Interp64-Sparse");

        if let Some(f) = flat {
            writeln!(
                report,
                "| {} | FlatMemory | {} | {} | baseline |",
                prog_name,
                format_duration(f.wall_time),
                f.cycles,
            )
            .unwrap();
        }
        if let (Some(s), Some(f)) = (sparse, flat) {
            let pct = ((s.wall_time.as_secs_f64() / f.wall_time.as_secs_f64()) - 1.0) * 100.0;
            writeln!(
                report,
                "| {} | SparseMemory | {} | {} | {:+.1}% |",
                prog_name,
                format_duration(s.wall_time),
                s.cycles,
                pct,
            )
            .unwrap();
        }
    }

    writeln!(report).unwrap();

    // ---- Section 3: Cost Model Consistency ----
    writeln!(report, "## 3. Cost Model Consistency").unwrap();
    writeln!(report).unwrap();
    writeln!(report, "| Program | Mode | Cycles | Exit Code | Match? |").unwrap();
    writeln!(report, "|---------|------|--------|-----------|--------|").unwrap();

    for &(prog_name, _) in PROGRAMS {
        let prog_results: Vec<&RunResult> =
            results.iter().filter(|r| r.program == prog_name).collect();

        // All modes should report the same cycle count (same cost model)
        let reference_cycles = prog_results.first().map(|r| r.cycles);

        for r in &prog_results {
            let matches = reference_cycles
                .map(|ref_c| ref_c == r.cycles)
                .unwrap_or(false);
            writeln!(
                report,
                "| {} | {} | {} | {} | {} |",
                r.program,
                r.mode,
                r.cycles,
                r.exit_code,
                if matches { "Yes" } else { "**NO**" },
            )
            .unwrap();
        }
    }

    writeln!(report).unwrap();

    // ---- Summary ----
    writeln!(report, "## Summary").unwrap();
    writeln!(report).unwrap();

    // Check if ASM is available
    #[cfg(has_asm)]
    {
        writeln!(report, "- **ASM mode:** Enabled").unwrap();
        for &(prog_name, _) in PROGRAMS {
            let asm_r = results
                .iter()
                .find(|r| r.program == prog_name && r.mode == "ASM");
            let interp_r = results
                .iter()
                .find(|r| r.program == prog_name && r.mode == "Interp64-Sparse");
            if let (Some(a), Some(i)) = (asm_r, interp_r) {
                let speedup = i.wall_time.as_secs_f64() / a.wall_time.as_secs_f64();
                writeln!(
                    report,
                    "- **{}:** ASM is {:.1}x faster than Interp64-Sparse",
                    prog_name, speedup
                )
                .unwrap();
            }
        }
    }
    #[cfg(not(has_asm))]
    {
        writeln!(
            report,
            "- **ASM mode:** Not available (compiled without `has_asm`)"
        )
        .unwrap();
    }

    // Memory backend verdict
    for &(prog_name, _) in PROGRAMS {
        let flat = results
            .iter()
            .find(|r| r.program == prog_name && r.mode == "Interp64-Flat");
        let sparse = results
            .iter()
            .find(|r| r.program == prog_name && r.mode == "Interp64-Sparse");
        if let (Some(f), Some(s)) = (flat, sparse) {
            let ratio = s.wall_time.as_secs_f64() / f.wall_time.as_secs_f64();
            if ratio > 1.05 {
                writeln!(
                    report,
                    "- **{} memory:** FlatMemory is {:.1}x faster than SparseMemory",
                    prog_name, ratio
                )
                .unwrap();
            } else if ratio < 0.95 {
                writeln!(
                    report,
                    "- **{} memory:** SparseMemory is {:.1}x faster than FlatMemory",
                    prog_name,
                    1.0 / ratio
                )
                .unwrap();
            } else {
                writeln!(
                    report,
                    "- **{} memory:** FlatMemory and SparseMemory perform similarly ({:.2}x ratio)",
                    prog_name, ratio
                )
                .unwrap();
            }
        }
    }

    // Cost model consistency verdict
    let all_consistent = PROGRAMS.iter().all(|&(prog_name, _)| {
        let prog_results: Vec<&RunResult> =
            results.iter().filter(|r| r.program == prog_name).collect();
        let ref_cycles = prog_results.first().map(|r| r.cycles);
        prog_results
            .iter()
            .all(|r| ref_cycles.map(|c| c == r.cycles).unwrap_or(false))
    });

    if all_consistent {
        writeln!(
            report,
            "- **Cost model:** Consistent across all execution modes"
        )
        .unwrap();
    } else {
        writeln!(
            report,
            "- **Cost model:** **INCONSISTENCY DETECTED** -- cycle counts differ between modes"
        )
        .unwrap();
    }

    writeln!(report).unwrap();

    report
}

fn report_benchmark(c: &mut Criterion) {
    // Run a trivial criterion benchmark so this group is valid
    c.bench_function("report_generation_overhead", |b| {
        b.iter(|| {
            // Minimal work -- the real report runs outside criterion
            std::hint::black_box(42)
        });
    });

    // Collect results and write the markdown report
    eprintln!("\n=== Collecting data for markdown report ===\n");
    let results = collect_results();

    let report = generate_report(&results);

    let report_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("benchmarks")
        .join("reports");
    fs::create_dir_all(&report_dir).expect("Failed to create report directory");

    let report_path = report_dir.join("ckb-vm-report.md");
    let mut f = fs::File::create(&report_path).expect("Failed to create report file");
    f.write_all(report.as_bytes())
        .expect("Failed to write report");

    eprintln!("Report written to: {}", report_path.display());
    eprintln!("\n--- Report preview ---\n{}", report);
}

// ---------------------------------------------------------------------------
// Criterion harness
// ---------------------------------------------------------------------------

criterion_group!(
    benches,
    execution_mode_benchmarks,
    memory_backend_benchmarks,
    report_benchmark,
);
criterion_main!(benches);
