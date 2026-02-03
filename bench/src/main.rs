use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

macro_rules! line {
    ($out:expr) => {
        write_line($out, format_args!(""))
    };
    ($out:expr, $($arg:tt)*) => {
        write_line($out, format_args!($($arg)*))
    };
}

fn write_line<W: io::Write>(out: &mut W, args: std::fmt::Arguments) -> io::Result<()> {
    out.write_fmt(args)?;
    out.write_all(b"\n")?;
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::os::raw::{c_int, c_long, c_void};

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct TimeVal {
    tv_sec: c_long,
    tv_usec: c_long,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RUsage {
    ru_utime: TimeVal,
    ru_stime: TimeVal,
    ru_maxrss: c_long,
    ru_ixrss: c_long,
    ru_idrss: c_long,
    ru_isrss: c_long,
    ru_minflt: c_long,
    ru_majflt: c_long,
    ru_nswap: c_long,
    ru_inblock: c_long,
    ru_oublock: c_long,
    ru_msgsnd: c_long,
    ru_msgrcv: c_long,
    ru_nsignals: c_long,
    ru_nvcsw: c_long,
    ru_nivcsw: c_long,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
extern "C" {
    fn wait4(pid: c_int, status: *mut c_int, options: c_int, rusage: *mut RUsage) -> c_int;
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
const WNOHANG: c_int = 1;

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn timeval_secs(tv: TimeVal) -> f64 {
    tv.tv_sec as f64 + (tv.tv_usec as f64 / 1_000_000.0)
}

#[cfg(target_os = "linux")]
fn rss_mib(rss: c_long) -> f64 {
    // Linux reports ru_maxrss in KiB.
    rss as f64 / 1024.0
}

#[cfg(target_os = "macos")]
fn rss_mib(rss: c_long) -> f64 {
    // macOS reports ru_maxrss in bytes.
    rss as f64 / 1024.0 / 1024.0
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn rss_mib(_rss: i64) -> f64 {
    0.0
}

#[cfg(target_os = "linux")]
fn fd_count(pid: u32) -> Option<usize> {
    let path = format!("/proc/{pid}/fd");
    fs::read_dir(path).ok().map(|entries| entries.count())
}

#[cfg(target_os = "macos")]
#[repr(C)]
struct ProcFdInfo {
    proc_fd: i32,
    proc_fdtype: u32,
}

#[cfg(target_os = "macos")]
extern "C" {
    fn proc_pidinfo(
        pid: c_int,
        flavor: c_int,
        arg: u64,
        buffer: *mut c_void,
        buffersize: c_int,
    ) -> c_int;
}

#[cfg(target_os = "macos")]
const PROC_PIDLISTFDS: c_int = 1;

#[cfg(target_os = "macos")]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RUsageInfoV2 {
    ri_uuid: [u8; 16],
    ri_user_time: u64,
    ri_system_time: u64,
    ri_pkg_idle_wkups: u64,
    ri_interrupt_wkups: u64,
    ri_pageins: u64,
    ri_wired_size: u64,
    ri_resident_size: u64,
    ri_phys_footprint: u64,
    ri_proc_start_abstime: u64,
    ri_proc_exit_abstime: u64,
    ri_child_user_time: u64,
    ri_child_system_time: u64,
    ri_child_pkg_idle_wkups: u64,
    ri_child_interrupt_wkups: u64,
    ri_child_pageins: u64,
    ri_child_elapsed_abstime: u64,
    ri_diskio_bytesread: u64,
    ri_diskio_byteswritten: u64,
}

#[cfg(target_os = "macos")]
extern "C" {
    fn proc_pid_rusage(pid: c_int, flavor: c_int, buffer: *mut c_void) -> c_int;
}

#[cfg(target_os = "macos")]
const RUSAGE_INFO_V2: c_int = 2;

#[cfg(target_os = "macos")]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RUsageInfoV4 {
    ri_uuid: [u8; 16],
    ri_user_time: u64,
    ri_system_time: u64,
    ri_pkg_idle_wkups: u64,
    ri_interrupt_wkups: u64,
    ri_pageins: u64,
    ri_wired_size: u64,
    ri_resident_size: u64,
    ri_phys_footprint: u64,
    ri_proc_start_abstime: u64,
    ri_proc_exit_abstime: u64,
    ri_child_user_time: u64,
    ri_child_system_time: u64,
    ri_child_pkg_idle_wkups: u64,
    ri_child_interrupt_wkups: u64,
    ri_child_pageins: u64,
    ri_child_elapsed_abstime: u64,
    ri_diskio_bytesread: u64,
    ri_diskio_byteswritten: u64,
    ri_cpu_time_qos_default: u64,
    ri_cpu_time_qos_maintenance: u64,
    ri_cpu_time_qos_background: u64,
    ri_cpu_time_qos_utility: u64,
    ri_cpu_time_qos_legacy: u64,
    ri_cpu_time_qos_user_initiated: u64,
    ri_cpu_time_qos_user_interactive: u64,
    ri_billed_system_time: u64,
    ri_serviced_system_time: u64,
    ri_logical_bytes_read: u64,
    ri_logical_bytes_written: u64,
}

#[cfg(target_os = "macos")]
const RUSAGE_INFO_V4: c_int = 4;

#[cfg(target_os = "macos")]
fn fd_count(pid: u32) -> Option<usize> {
    unsafe {
        let size = proc_pidinfo(pid as c_int, PROC_PIDLISTFDS, 0, std::ptr::null_mut(), 0);
        if size <= 0 {
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        let ret = proc_pidinfo(
            pid as c_int,
            PROC_PIDLISTFDS,
            0,
            buf.as_mut_ptr() as *mut c_void,
            size,
        );
        if ret <= 0 {
            return None;
        }
        let count = (ret as usize) / std::mem::size_of::<ProcFdInfo>();
        Some(count)
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn fd_count(_pid: u32) -> Option<usize> {
    None
}

#[cfg(target_os = "linux")]
fn read_io_snapshot(pid: u32) -> Option<IoSnapshot> {
    let path = format!("/proc/{pid}/io");
    let data = fs::read_to_string(path).ok()?;
    let mut read_bytes = None;
    let mut write_bytes = None;
    let mut rchar = None;
    let mut wchar = None;
    let mut syscr = None;
    let mut syscw = None;
    for line in data.lines() {
        if let Some(rest) = line.strip_prefix("read_bytes:") {
            read_bytes = rest.trim().parse::<u64>().ok();
        } else if let Some(rest) = line.strip_prefix("write_bytes:") {
            write_bytes = rest.trim().parse::<u64>().ok();
        } else if let Some(rest) = line.strip_prefix("rchar:") {
            rchar = rest.trim().parse::<u64>().ok();
        } else if let Some(rest) = line.strip_prefix("wchar:") {
            wchar = rest.trim().parse::<u64>().ok();
        } else if let Some(rest) = line.strip_prefix("syscr:") {
            syscr = rest.trim().parse::<u64>().ok();
        } else if let Some(rest) = line.strip_prefix("syscw:") {
            syscw = rest.trim().parse::<u64>().ok();
        }
    }
    let disk_bytes = match (read_bytes, write_bytes) {
        (Some(r), Some(w)) => r + w,
        (Some(r), None) => r,
        (None, Some(w)) => w,
        _ => 0,
    };
    let logical_bytes = match (rchar, wchar) {
        (Some(r), Some(w)) => r + w,
        (Some(r), None) => r,
        (None, Some(w)) => w,
        _ => 0,
    };
    let ops = match (syscr, syscw) {
        (Some(r), Some(w)) => Some(r + w),
        (Some(r), None) => Some(r),
        (None, Some(w)) => Some(w),
        _ => None,
    };
    if disk_bytes == 0 && logical_bytes == 0 && ops.is_none() {
        return None;
    }
    Some(IoSnapshot {
        logical_bytes,
        disk_bytes,
        ops,
    })
}

#[cfg(target_os = "macos")]
fn read_io_snapshot(pid: u32) -> Option<IoSnapshot> {
    let mut info_v4 = RUsageInfoV4::default();
    let ret_v4 = unsafe {
        proc_pid_rusage(
            pid as c_int,
            RUSAGE_INFO_V4,
            &mut info_v4 as *mut RUsageInfoV4 as *mut c_void,
        )
    };
    if ret_v4 == 0 {
        let logical = info_v4.ri_logical_bytes_read + info_v4.ri_logical_bytes_written;
        let disk = info_v4.ri_diskio_bytesread + info_v4.ri_diskio_byteswritten;
        return Some(IoSnapshot {
            logical_bytes: logical,
            disk_bytes: disk,
            ops: None,
        });
    }
    let mut info_v2 = RUsageInfoV2::default();
    let ret_v2 = unsafe {
        proc_pid_rusage(
            pid as c_int,
            RUSAGE_INFO_V2,
            &mut info_v2 as *mut RUsageInfoV2 as *mut c_void,
        )
    };
    if ret_v2 != 0 {
        return None;
    }
    Some(IoSnapshot {
        logical_bytes: info_v2.ri_diskio_bytesread + info_v2.ri_diskio_byteswritten,
        disk_bytes: info_v2.ri_diskio_bytesread + info_v2.ri_diskio_byteswritten,
        ops: None,
    })
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn read_io_snapshot(_pid: u32) -> Option<IoSnapshot> {
    None
}

#[derive(Debug)]
struct BenchConfig {
    benchmark_steps: Vec<usize>,
    benchmark_tools: Vec<BenchTool>,
    hooks: Vec<Hook>,
}

#[derive(Debug)]
struct BenchTool {
    name: String,
    bin: String,
    args: Vec<String>,
}

#[derive(Debug, Clone)]
struct Hook {
    hook_type: String,
    command: String,
}

struct ResolvedTool {
    name: String,
    bin: String,
    args: Vec<String>,
    missing: bool,
}

#[derive(Clone, Copy, Default)]
struct IoSnapshot {
    logical_bytes: u64,
    disk_bytes: u64,
    ops: Option<u64>,
}

fn main() -> io::Result<()> {
    let root_dir = env::current_dir()?;
    let config_path = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| root_dir.join("bench/bench-config.yaml"));

    let config = read_config(&config_path)?;
    let files_dir = root_dir.join("bench/files");
    let output_path = root_dir.join("docs/BENCHMARK.md");
    let resource_runs: usize = env::var("RESOURCE_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20)
        .max(1);
    let bench_runs: usize = env::var("BENCH_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3)
        .max(1);

    let tools = resolve_tools(&root_dir, &config.benchmark_tools);
    run_hooks(&root_dir, &config.hooks, "before_all")?;

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = fs::File::create(&output_path)?;
    let mut out = io::BufWriter::new(file);
    line!(&mut out, "# Benchmarks")?;
    line!(&mut out)?;
    line!(&mut out, "## Environment")?;
    for line in environment_info() {
        line!(&mut out, "{line}")?;
    }
    line!(&mut out)?;
    line!(&mut out, "## Commands")?;
    line!(
        &mut out,
        "- ./bench/bench-stats (hyperfine --shell none --warmup 1 --runs {})",
        bench_runs
    )?;
    for tool in &tools {
        if tool.missing {
            line!(&mut out, "- {}: {} (missing)", tool.name, tool.bin)?;
        }
    }
    line!(&mut out)?;
    line!(&mut out, "## Dataset")?;
    line!(
        &mut out,
        "- Generated by bench (Rust) using the baked-in Biome config template."
    )?;
    line!(
        &mut out,
        "- File counts per section: {}",
        config
            .benchmark_steps
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    )?;
    line!(&mut out)?;

    for (idx, step) in config.benchmark_steps.iter().enumerate() {
        if idx == 0 {
            line!(&mut out, "## Reference ({} files)", step)?;
        } else {
            line!(&mut out, "## Target ({} files)", step)?;
        }
        run_hooks(&root_dir, &config.hooks, "before_each")?;
        generate_files(&files_dir, *step)?;

        let md_path = run_hyperfine(&root_dir, &files_dir, &tools, bench_runs)?;
        append_hyperfine_markdown(&mut out, &md_path)?;
        let _ = fs::remove_file(md_path);
        line!(&mut out)?;
        write_resource_section(&mut out, &tools, &files_dir, resource_runs)?;
        line!(&mut out)?;
        cleanup_files(&files_dir)?;
        run_hooks(&root_dir, &config.hooks, "after_each")?;
    }

    out.flush()?;
    drop(out);
    run_hooks(&root_dir, &config.hooks, "after_all")?;
    Ok(())
}

fn read_config(path: &Path) -> io::Result<BenchConfig> {
    let data = fs::read_to_string(path)?;
    let trimmed = data.trim_start();
    if trimmed.starts_with('{') {
        parse_json_config(trimmed)
    } else {
        parse_yaml_config(&data)
    }
}

fn parse_yaml_config(input: &str) -> io::Result<BenchConfig> {
    let mut steps = Vec::new();
    let mut tools = Vec::new();
    let mut hooks = Vec::new();
    let mut section = "";
    let mut current: Option<BenchTool> = None;
    let mut current_hook: Option<Hook> = None;

    for raw in input.lines() {
        let line = raw.split('#').next().unwrap_or("").trim_end();
        if line.trim().is_empty() {
            continue;
        }
        let trimmed = line.trim_start();
        if trimmed == "benchmark_steps:" {
            section = "steps";
            continue;
        }
        if trimmed == "benchmark_tools:" {
            section = "tools";
            continue;
        }
        if trimmed == "hooks:" {
            section = "hooks";
            continue;
        }

        match section {
            "steps" => {
                if trimmed.starts_with('-') {
                    let value = trimmed.trim_start_matches('-').trim();
                    if let Ok(num) = value.parse::<usize>() {
                        steps.push(num);
                    }
                }
            }
            "tools" => {
                if trimmed.starts_with('-') {
                    if let Some(hook) = current_hook.take() {
                        hooks.push(hook);
                    }
                    if let Some(tool) = current.take() {
                        tools.push(tool);
                    }
                    let name = parse_kv_value(trimmed, "name").unwrap_or_default();
                    current = Some(BenchTool {
                        name,
                        bin: String::new(),
                        args: Vec::new(),
                    });
                    continue;
                }
                if let Some(tool) = current.as_mut() {
                    if let Some(value) = parse_kv_value(trimmed, "name") {
                        tool.name = value;
                    } else if let Some(value) = parse_kv_value(trimmed, "bin") {
                        tool.bin = value;
                    } else if let Some(value) = parse_kv_value(trimmed, "args") {
                        tool.args = parse_inline_args(&value);
                    }
                }
            }
            "hooks" => {
                if trimmed.starts_with('-') {
                    if let Some(tool) = current.take() {
                        tools.push(tool);
                    }
                    if let Some(hook) = current_hook.take() {
                        hooks.push(hook);
                    }
                    let hook_type = parse_kv_value(trimmed, "type").unwrap_or_default();
                    current_hook = Some(Hook {
                        hook_type,
                        command: String::new(),
                    });
                    continue;
                }
                if let Some(hook) = current_hook.as_mut() {
                    if let Some(value) = parse_kv_value(trimmed, "type") {
                        hook.hook_type = value;
                    } else if let Some(value) = parse_kv_value(trimmed, "command") {
                        hook.command = value;
                    }
                }
            }
            _ => {}
        }
    }

    if let Some(tool) = current.take() {
        tools.push(tool);
    }
    if let Some(hook) = current_hook.take() {
        hooks.push(hook);
    }

    if steps.is_empty() || tools.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid YAML config",
        ));
    }

    Ok(BenchConfig {
        benchmark_steps: steps,
        benchmark_tools: tools,
        hooks,
    })
}

fn parse_kv_value(line: &str, key: &str) -> Option<String> {
    let trimmed = line.trim_start_matches('-').trim();
    let mut parts = trimmed.splitn(2, ':');
    let k = parts.next()?.trim();
    let v = parts.next()?.trim();
    if k != key {
        return None;
    }
    Some(unquote(v))
}

fn unquote(value: &str) -> String {
    let v = value.trim();
    if (v.starts_with('"') && v.ends_with('"')) || (v.starts_with('\'') && v.ends_with('\'')) {
        v[1..v.len().saturating_sub(1)].to_string()
    } else {
        v.to_string()
    }
}

fn parse_inline_args(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut v = value.trim();
    if v.is_empty() || v == "[]" {
        return out;
    }
    if v.starts_with('[') && v.ends_with(']') && v.len() >= 2 {
        v = &v[1..v.len() - 1];
    }
    for part in v.split(',') {
        let arg = unquote(part.trim());
        if !arg.is_empty() {
            out.push(arg);
        }
    }
    out
}

fn parse_command(command: &str) -> io::Result<Vec<String>> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut chars = command.chars().peekable();
    let mut in_single = false;
    let mut in_double = false;

    while let Some(ch) = chars.next() {
        if in_single {
            if ch == '\'' {
                in_single = false;
            } else {
                current.push(ch);
            }
            continue;
        }
        if in_double {
            match ch {
                '"' => in_double = false,
                '\\' => {
                    if let Some(next) = chars.next() {
                        current.push(next);
                    }
                }
                _ => current.push(ch),
            }
            continue;
        }
        match ch {
            '\'' => in_single = true,
            '"' => in_double = true,
            '\\' => {
                if let Some(next) = chars.next() {
                    current.push(next);
                }
            }
            c if c.is_whitespace() => {
                if !current.is_empty() {
                    args.push(current.clone());
                    current.clear();
                }
            }
            _ => current.push(ch),
        }
    }

    if in_single || in_double {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unterminated quote in hook command",
        ));
    }

    if !current.is_empty() {
        args.push(current);
    }
    if args.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "hook command is empty",
        ));
    }
    Ok(args)
}

#[derive(Debug)]
enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

struct JsonParser<'a> {
    input: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            input: input.as_bytes(),
            pos: 0,
        }
    }

    fn parse(mut self) -> Result<JsonValue, String> {
        let value = self.parse_value()?;
        self.skip_ws();
        if self.pos != self.input.len() {
            return Err("trailing characters".into());
        }
        Ok(value)
    }

    fn peek(&self) -> Option<u8> {
        self.input.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let ch = self.peek()?;
        self.pos += 1;
        Some(ch)
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.pos += 1;
        }
    }

    fn parse_value(&mut self) -> Result<JsonValue, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => self.parse_string().map(JsonValue::String),
            Some(b'-') | Some(b'0'..=b'9') => self.parse_number().map(JsonValue::Number),
            Some(b't') => self.parse_literal(b"true", JsonValue::Bool(true)),
            Some(b'f') => self.parse_literal(b"false", JsonValue::Bool(false)),
            Some(b'n') => self.parse_literal(b"null", JsonValue::Null),
            _ => Err("unexpected token".into()),
        }
    }

    fn parse_literal(&mut self, literal: &[u8], value: JsonValue) -> Result<JsonValue, String> {
        if self.input.len() >= self.pos + literal.len()
            && &self.input[self.pos..self.pos + literal.len()] == literal
        {
            self.pos += literal.len();
            Ok(value)
        } else {
            Err("invalid literal".into())
        }
    }

    fn parse_object(&mut self) -> Result<JsonValue, String> {
        self.expect(b'{')?;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonValue::Object(items));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            self.expect(b':')?;
            let value = self.parse_value()?;
            items.push((key, value));
            self.skip_ws();
            match self.next() {
                Some(b',') => continue,
                Some(b'}') => break,
                _ => return Err("expected , or }".into()),
            }
        }
        Ok(JsonValue::Object(items))
    }

    fn parse_array(&mut self) -> Result<JsonValue, String> {
        self.expect(b'[')?;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            let value = self.parse_value()?;
            items.push(value);
            self.skip_ws();
            match self.next() {
                Some(b',') => continue,
                Some(b']') => break,
                _ => return Err("expected , or ]".into()),
            }
        }
        Ok(JsonValue::Array(items))
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = String::new();
        while let Some(ch) = self.next() {
            match ch {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = self.next().ok_or("invalid escape")?;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = self.take_hex4()?;
                            if let Some(ch) = std::char::from_u32(hex) {
                                out.push(ch);
                            } else {
                                return Err("invalid unicode escape".into());
                            }
                        }
                        _ => return Err("invalid escape".into()),
                    }
                }
                _ => out.push(ch as char),
            }
        }
        Err("unterminated string".into())
    }

    fn take_hex4(&mut self) -> Result<u32, String> {
        let mut value = 0u32;
        for _ in 0..4 {
            let ch = self.next().ok_or("incomplete unicode escape")?;
            let digit = match ch {
                b'0'..=b'9' => (ch - b'0') as u32,
                b'a'..=b'f' => (ch - b'a' + 10) as u32,
                b'A'..=b'F' => (ch - b'A' + 10) as u32,
                _ => return Err("invalid unicode escape".into()),
            };
            value = (value << 4) | digit;
        }
        Ok(value)
    }

    fn parse_number(&mut self) -> Result<f64, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e') | Some(b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+') | Some(b'-')) {
                self.pos += 1;
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let slice = &self.input[start..self.pos];
        let text = std::str::from_utf8(slice).map_err(|_| "invalid number")?;
        text.parse::<f64>().map_err(|_| "invalid number".into())
    }

    fn expect(&mut self, byte: u8) -> Result<(), String> {
        match self.next() {
            Some(b) if b == byte => Ok(()),
            _ => Err("unexpected token".into()),
        }
    }
}

fn parse_json_config(input: &str) -> io::Result<BenchConfig> {
    let value = JsonParser::new(input)
        .parse()
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    let obj = match value {
        JsonValue::Object(obj) => obj,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "expected JSON object",
            ))
        }
    };

    let steps_val = get_object_value(&obj, "benchmark_steps").ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "missing benchmark_steps")
    })?;
    let tools_val = get_object_value(&obj, "benchmark_tools").ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "missing benchmark_tools")
    })?;
    let hooks_val = get_object_value(&obj, "hooks");

    let steps = parse_json_steps(steps_val)?;
    let tools = parse_json_tools(tools_val)?;
    let hooks = hooks_val
        .map(parse_json_hooks)
        .transpose()?
        .unwrap_or_default();

    Ok(BenchConfig {
        benchmark_steps: steps,
        benchmark_tools: tools,
        hooks,
    })
}

fn get_object_value<'a>(obj: &'a [(String, JsonValue)], key: &str) -> Option<&'a JsonValue> {
    obj.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

fn parse_json_steps(value: &JsonValue) -> io::Result<Vec<usize>> {
    match value {
        JsonValue::Array(items) => {
            let mut steps = Vec::new();
            for item in items {
                match item {
                    JsonValue::Number(num) => steps.push(*num as usize),
                    _ => {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "benchmark_steps must be numbers",
                        ))
                    }
                }
            }
            Ok(steps)
        }
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "benchmark_steps must be an array",
        )),
    }
}

fn parse_json_tools(value: &JsonValue) -> io::Result<Vec<BenchTool>> {
    let mut tools = Vec::new();
    let arr = match value {
        JsonValue::Array(items) => items,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "benchmark_tools must be an array",
            ))
        }
    };

    for item in arr {
        let obj = match item {
            JsonValue::Object(obj) => obj,
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "tool must be an object",
                ))
            }
        };
        let name = match get_object_value(obj, "name") {
            Some(JsonValue::String(val)) => val.clone(),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "tool.name missing or invalid",
                ))
            }
        };
        let bin = match get_object_value(obj, "bin") {
            Some(JsonValue::String(val)) => val.clone(),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "tool.bin missing or invalid",
                ))
            }
        };
        let args = match get_object_value(obj, "args") {
            Some(JsonValue::Array(items)) => items
                .iter()
                .filter_map(|v| match v {
                    JsonValue::String(s) => Some(s.clone()),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        };
        tools.push(BenchTool { name, bin, args });
    }
    Ok(tools)
}

fn parse_json_hooks(value: &JsonValue) -> io::Result<Vec<Hook>> {
    let mut hooks = Vec::new();
    let arr = match value {
        JsonValue::Array(items) => items,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "hooks must be an array",
            ))
        }
    };

    for item in arr {
        let obj = match item {
            JsonValue::Object(obj) => obj,
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "hook must be an object",
                ))
            }
        };
        let hook_type = match get_object_value(obj, "type") {
            Some(JsonValue::String(val)) => val.clone(),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "hook.type missing or invalid",
                ))
            }
        };
        let command = match get_object_value(obj, "command") {
            Some(JsonValue::String(val)) => val.clone(),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "hook.command missing or invalid",
                ))
            }
        };
        hooks.push(Hook { hook_type, command });
    }
    Ok(hooks)
}

fn resolve_tools(root: &Path, tools: &[BenchTool]) -> Vec<ResolvedTool> {
    tools
        .iter()
        .map(|tool| {
            let bin_path = root.join(tool.bin.trim_start_matches("./"));
            let missing = !bin_path.exists();
            ResolvedTool {
                name: tool.name.clone(),
                bin: tool.bin.clone(),
                args: tool.args.clone(),
                missing,
            }
        })
        .collect()
}

fn run_hooks(root: &Path, hooks: &[Hook], hook_type: &str) -> io::Result<()> {
    for hook in hooks.iter().filter(|h| h.hook_type == hook_type) {
        ensure_bench_node_modules(root, &hook.command)?;
        let mut args = parse_command(&hook.command)?;
        if let Some(resolved) = resolve_hook_bin(root, &args[0]) {
            args[0] = resolved;
        }
        let mut cmd = Command::new(&args[0]);
        if args.len() > 1 {
            cmd.args(&args[1..]);
        }
        let status = cmd
            .current_dir(root)
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()?;
        if !status.success() {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                format!("hook `{}` failed with status {status}", hook.command),
            ));
        }
    }
    Ok(())
}

fn ensure_bench_node_modules(root: &Path, command: &str) -> io::Result<()> {
    if command.contains("bench/node_modules/.bin") {
        let bench_node_modules = root.join("bench/node_modules");
        if !bench_node_modules.exists() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "bench/node_modules is missing; run `bun install` or `npm install` in bench/",
            ));
        }
    }
    Ok(())
}

fn resolve_hook_bin(root: &Path, bin: &str) -> Option<String> {
    if bin.contains(std::path::MAIN_SEPARATOR) {
        return None;
    }
    let candidate = root.join("bench/node_modules/.bin").join(bin);
    if candidate.exists() {
        return candidate.to_str().map(|s| s.to_string());
    }
    let candidate = root.join("node_modules/.bin").join(bin);
    if candidate.exists() {
        return candidate.to_str().map(|s| s.to_string());
    }
    None
}

fn generate_files(dir: &Path, count: usize) -> io::Result<()> {
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    fs::create_dir_all(dir)?;

    let template = r#"
{
  "$schema": "https://biomejs.dev/schemas/2.3.11/schema.json",
  "formatter": {
    "enabled": true,
    "formatWithErrors": false,
    "lineWidth": 80,
    "indentStyle": "space",
    "indentWidth": 2,
    "lineEnding": "lf"
  },
  "vcs": { "enabled": true, "clientKind": "git", "useIgnoreFile": true },
  "linter": { "enabled": false },
  "javascript": {
    "formatter": {
      "enabled": true,
      "quoteStyle": "single",
      "trailingCommas": "none",
      "arrowParentheses": "always",
      "bracketSpacing": true,
      "bracketSameLine": true
    }
  },
  "json": {
    "parser": { "allowComments": true, "allowTrailingCommas": false },
    "formatter": { "enabled": true }
  }
}
"#;
    let template = template.trim_start().as_bytes();
    let mut name = String::with_capacity(24);
    let mut path = dir.to_path_buf();
    for i in 1..=count {
        name.clear();
        name.push_str("test");
        name.push_str(&i.to_string());
        name.push_str(".json");
        path.push(&name);
        let mut file = fs::File::create(&path)?;
        file.write_all(template)?;
        path.pop();
    }
    Ok(())
}

fn cleanup_files(dir: &Path) -> io::Result<()> {
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    Ok(())
}

fn run_hyperfine(
    root: &Path,
    files_dir: &Path,
    tools: &[ResolvedTool],
    runs: usize,
) -> io::Result<PathBuf> {
    let mut args: Vec<String> = Vec::with_capacity(8 + tools.len() * 3);
    args.push("--shell".into());
    args.push("none".into());
    args.push("--warmup".into());
    args.push("1".into());
    args.push("--runs".into());
    args.push(runs.to_string());
    args.push("--show-output".into());

    for tool in tools {
        if tool.missing {
            continue;
        }
        let mut cmd = String::with_capacity(tool.bin.len() + tool.args.len() * 8 + 32);
        cmd.push_str(&tool.bin);
        for arg in &tool.args {
            cmd.push(' ');
            cmd.push_str(arg);
        }
        cmd.push(' ');
        cmd.push_str(path_to_str(files_dir));

        args.push("--command-name".into());
        args.push(tool.name.clone());
        args.push(cmd);
    }

    let mut tmp_path = env::temp_dir();
    tmp_path.push(format!("json5_fmt_bench_{}.md", std::process::id()));
    args.push("--export-markdown".into());
    args.push(path_to_str(&tmp_path).to_string());

    let status = Command::new("hyperfine")
        .args(&args)
        .current_dir(root)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()?;
    if !status.success() {
        return Err(io::Error::new(
            io::ErrorKind::Other,
            format!("hyperfine exited with status {status}"),
        ));
    }
    Ok(tmp_path)
}

struct HyperRow {
    command: String,
    mean: String,
    min: String,
    max: String,
    rel: String,
    mean_value: f64,
}

fn append_hyperfine_markdown<W: io::Write>(out: &mut W, path: &Path) -> io::Result<()> {
    let content = fs::read_to_string(path)?;
    let mut rows = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') || !trimmed.contains('`') {
            continue;
        }
        let parts: Vec<_> = trimmed
            .trim_matches('|')
            .split('|')
            .map(|s| s.trim())
            .collect();
        if parts.len() < 5 {
            continue;
        }
        let command = parts[0].to_string();
        let mean = parts[1].to_string();
        let min = parts[2].to_string();
        let max = parts[3].to_string();
        let rel = parts[4].to_string();
        let mean_value = parse_mean_ms(&mean).unwrap_or(f64::INFINITY);
        rows.push(HyperRow {
            command,
            mean,
            min,
            max,
            rel,
            mean_value,
        });
    }

    if rows.is_empty() {
        let file = fs::File::open(path)?;
        let mut reader = io::BufReader::with_capacity(64 * 1024, file);
        io::copy(&mut reader, out)?;
        return Ok(());
    }

    let cmd_width = rows
        .iter()
        .map(|r| r.command.len())
        .max()
        .unwrap_or(7)
        .max("Command".len());
    line!(
        out,
        "| {:<width$} | {:>11} | {:>9} | {:>9} | {:>11} |",
        "Command",
        "Mean \\[ms\\]",
        "Min \\[ms\\]",
        "Max \\[ms\\]",
        "Relative",
        width = cmd_width
    )?;
    let cmd_rule = "-".repeat(cmd_width.max(3));
    line!(
        out,
        "| :{cmd_rule} | -----------: | ---------: | ---------: | -----------: |"
    )?;

    for row in &rows {
        line!(
            out,
            "| {:<width$} | {:>11} | {:>9} | {:>9} | {:>11} |",
            row.command,
            row.mean,
            row.min,
            row.max,
            row.rel,
            width = cmd_width
        )?;
    }

    let mut sorted = rows;
    sorted.sort_by(|a, b| a.mean_value.partial_cmp(&b.mean_value).unwrap());
    if let (Some(fast), Some(slow)) = (sorted.first(), sorted.last()) {
        let fast_cmd = trim_backticks(&fast.command);
        let slow_cmd = trim_backticks(&slow.command);
        line!(out)?;
        line!(out, "Fastest is: `{fast_cmd}`.")?;
        line!(out, "Slowest is: `{slow_cmd}`.")?;
    }
    Ok(())
}

fn parse_mean_ms(value: &str) -> Option<f64> {
    value
        .split_whitespace()
        .next()
        .and_then(|v| v.parse::<f64>().ok())
}

fn trim_backticks(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.starts_with('`') && trimmed.ends_with('`') && trimmed.len() >= 2 {
        trimmed[1..trimmed.len() - 1].to_string()
    } else {
        trimmed.to_string()
    }
}

fn write_resource_section<W: io::Write>(
    out: &mut W,
    tools: &[ResolvedTool],
    files_dir: &Path,
    resource_runs: usize,
) -> io::Result<()> {
    line!(out, "### Resource Usage (single run)")?;
    line!(out)?;
    if resource_runs > 1 {
        line!(
            out,
            "- Resource sampling: {resource_runs} sequential runs per command"
        )?;
        line!(out)?;
    }
    let size = dataset_size_mib(files_dir);
    line!(
        out,
        "- Dataset size: {}",
        size.unwrap_or_else(|| "n/a".into())
    )?;
    line!(out)?;
    line!(
        out,
        "| Command | CPU usage | Memory usage | Disk usage | File descriptor | IO Access |"
    )?;
    line!(out, "| :-- | --: | --: | --: | --: | --: |")?;

    for tool in tools {
        if tool.missing {
            line!(
                out,
                "| {} | n/a | n/a | n/a | n/a | n/a |",
                tool.name
            )?;
            continue;
        }
        let stats = sample_stats(tool, files_dir, resource_runs)?;
        line!(
            out,
            "| {} | {} | {} | {} | {} | {} |",
            tool.name, stats.cpu, stats.mem, stats.disk_bps, stats.fd, stats.io_ops
        )?;
    }
    Ok(())
}

struct StatsRow {
    cpu: String,
    mem: String,
    disk_bps: String,
    fd: String,
    io_ops: String,
}

fn sample_stats(
    tool: &ResolvedTool,
    files_dir: &Path,
    runs: usize,
) -> io::Result<StatsRow> {
    let mut total_wall = Duration::from_secs(0);
    let mut total_user = 0.0f64;
    let mut total_sys = 0.0f64;
    let mut max_rss: i64 = 0;
    let mut total_io_bytes: u64 = 0;
    let mut total_logical_bytes: u64 = 0;
    let mut total_io_ops: Option<u64> = None;
    let mut max_fd: Option<usize> = None;
    let mut had_rusage = false;
    let mut had_io = false;

    for _ in 0..runs {
        let start = Instant::now();

        let mut cmd = Command::new(&tool.bin);
        cmd.args(&tool.args)
            .arg(files_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        let mut child = cmd.spawn().map_err(|err| {
            io::Error::new(
                io::ErrorKind::Other,
                format!("failed to run {}: {err}", tool.bin),
            )
        })?;

        let pid = child.id();
        let io_start = read_io_snapshot(pid);
        let mut io_end = io_start;
        if io_start.is_some() {
            had_io = true;
        }
        let mut usage: Option<RUsage> = None;

        if let Some(fd) = fd_count(pid) {
            max_fd = Some(max_fd.map_or(fd, |cur| cur.max(fd)));
        }

        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            let mut status: c_int = 0;
            let mut run_usage: RUsage = unsafe { std::mem::zeroed() };
            loop {
                let res = unsafe { wait4(pid as c_int, &mut status, WNOHANG, &mut run_usage) };
                if res == 0 {
                    if let Some(snapshot) = read_io_snapshot(pid) {
                        io_end = Some(snapshot);
                        had_io = true;
                    }
                    if let Some(fd) = fd_count(pid) {
                        max_fd = Some(max_fd.map_or(fd, |cur| cur.max(fd)));
                    }
                    std::thread::sleep(Duration::from_millis(1));
                    continue;
                }
                if res == pid as c_int {
                    usage = Some(run_usage);
                    break;
                }
                if res == -1 {
                    let _ = child.wait();
                    break;
                }
                break;
            }
        }

        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            let _ = child.wait();
        }

        total_wall += start.elapsed();
        if let (Some(start), Some(end)) = (io_start, io_end) {
            total_logical_bytes = total_logical_bytes
                .saturating_add(end.logical_bytes.saturating_sub(start.logical_bytes));
            total_io_bytes = total_io_bytes
                .saturating_add(end.disk_bytes.saturating_sub(start.disk_bytes));
            if let (Some(start_ops), Some(end_ops)) = (start.ops, end.ops) {
                let delta = end_ops.saturating_sub(start_ops);
                total_io_ops = Some(total_io_ops.unwrap_or(0).saturating_add(delta));
            }
        }
        if let Some(run) = usage {
            had_rusage = true;
            total_user += timeval_secs(run.ru_utime);
            total_sys += timeval_secs(run.ru_stime);
            if run.ru_maxrss as i64 > max_rss {
                max_rss = run.ru_maxrss as i64;
            }
        }
    }

    let wall_secs = total_wall.as_secs_f64();
    let cpu_pct = if had_rusage && wall_secs > 0.0 {
        Some(((total_user + total_sys) / wall_secs) * 100.0)
    } else {
        None
    };

    let mem = if had_rusage && max_rss > 0 {
        Some(rss_mib(max_rss as c_long))
    } else {
        None
    };

    let disk_bytes = if total_io_bytes > 0 {
        total_io_bytes
    } else {
        total_logical_bytes
    };
    let disk_rate = if had_io && wall_secs > 0.0 {
        Some((disk_bytes as f64) / wall_secs)
    } else {
        None
    };

    let io_access = if let Some(ops) = total_io_ops {
        format_ops(ops)
    } else if had_io {
        format_bytes(total_logical_bytes)
    } else {
        "n/a".to_string()
    };

    Ok(StatsRow {
        cpu: cpu_pct
            .map(|v| format!("{v:.1}%"))
            .unwrap_or_else(|| "n/a".to_string()),
        mem: mem
            .map(|v| format!("{v:.1}MiB"))
            .unwrap_or_else(|| "n/a".to_string()),
        disk_bps: disk_rate
            .map(format_rate)
            .unwrap_or_else(|| "n/a".to_string()),
        fd: max_fd
            .map(|v| v.to_string())
            .unwrap_or_else(|| "n/a".to_string()),
        io_ops: io_access,
    })
}

fn format_rate(bytes_per_sec: f64) -> String {
    if bytes_per_sec <= 0.0 {
        return "0".to_string();
    }
    let (value, unit) = format_bytes_value(bytes_per_sec);
    format!("{value:.1} {unit}/s")
}

fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return "0".to_string();
    }
    let (value, unit) = format_bytes_value(bytes as f64);
    if unit == "B" {
        format!("{value:.0} {unit}")
    } else {
        format!("{value:.1} {unit}")
    }
}

fn format_ops(ops: u64) -> String {
    if ops == 0 {
        return "0".to_string();
    }
    if ops >= 1_000_000_000 {
        return format!("{:.1}B ops", ops as f64 / 1_000_000_000.0);
    }
    if ops >= 1_000_000 {
        return format!("{:.1}M ops", ops as f64 / 1_000_000.0);
    }
    if ops >= 1_000 {
        return format!("{:.1}k ops", ops as f64 / 1_000.0);
    }
    format!("{ops} ops")
}

fn format_bytes_value(value: f64) -> (f64, &'static str) {
    const KIB: f64 = 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    const TIB: f64 = 1024.0 * 1024.0 * 1024.0 * 1024.0;
    if value >= TIB {
        (value / TIB, "TiB")
    } else if value >= GIB {
        (value / GIB, "GiB")
    } else if value >= MIB {
        (value / MIB, "MiB")
    } else if value >= KIB {
        (value / KIB, "KiB")
    } else {
        (value, "B")
    }
}

fn dataset_size_mib(dir: &Path) -> Option<String> {
    let mut total: u64 = 0;
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        if let Ok(metadata) = entry.metadata() {
            total += metadata.len();
        }
    }
    Some(format!("{:.1} MiB", (total as f64) / (1024.0 * 1024.0)))
}

fn environment_info() -> Vec<String> {
    let mut info = Vec::new();
    let date = Command::new("date")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "n/a".to_string());
    let os = Command::new("uname")
        .args(["-rs"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "n/a".to_string());
    info.push(format!("- Date: {date}"));
    info.push(format!("- OS: {os}"));

    let os_name = env::consts::OS;
    if os_name == "macos" {
        info.push(format!(
            "- CPU: {}",
            sysctl_value("machdep.cpu.brand_string").unwrap_or_else(|| "n/a".into())
        ));
        info.push(format!(
            "- Cores: {}",
            sysctl_value("machdep.cpu.core_count").unwrap_or_else(|| "n/a".into())
        ));
        info.push(format!(
            "- RAM: {}",
            sysctl_value("hw.memsize").unwrap_or_else(|| "n/a".into())
        ));
    } else if os_name == "linux" {
        info.push(format!(
            "- CPU: {}",
            read_cpuinfo().unwrap_or_else(|| "n/a".into())
        ));
        info.push(format!(
            "- Cores: {}",
            std::thread::available_parallelism()
                .map(|n| n.get().to_string())
                .unwrap_or_else(|_| "n/a".into())
        ));
        info.push(format!(
            "- RAM: {}",
            read_meminfo().unwrap_or_else(|| "n/a".into())
        ));
    } else {
        info.push("- CPU: n/a".into());
        info.push("- Cores: n/a".into());
        info.push("- RAM: n/a".into());
    }

    info
}

fn sysctl_value(key: &str) -> Option<String> {
    Command::new("sysctl")
        .args(["-n", key])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
}

fn read_cpuinfo() -> Option<String> {
    let data = fs::read_to_string("/proc/cpuinfo").ok()?;
    for line in data.lines() {
        if let Some(rest) = line.strip_prefix("model name") {
            return rest.split(':').nth(1).map(|s| s.trim().to_string());
        }
    }
    None
}

fn read_meminfo() -> Option<String> {
    let data = fs::read_to_string("/proc/meminfo").ok()?;
    for line in data.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            return Some(rest.trim().to_string());
        }
    }
    None
}

fn path_to_str(path: &Path) -> &str {
    path.to_str().unwrap_or("bench/files")
}
