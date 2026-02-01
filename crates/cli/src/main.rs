use json5_fmt_core::config::FormatterConfig;
use json5_fmt_core::error::ParseError;
use json5_fmt_core::formatter::Output;
use json5_fmt_core::{check, format_with_output, FormatOptions, ParserOptions};
use memmap2::Mmap;
use rayon::prelude::*;
use std::collections::{BTreeSet, HashMap};
use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::exit;
use std::time::{Duration, Instant};
use walkdir::WalkDir;

const EXIT_SUCCESS: i32 = 0;
const EXIT_FAILURE: i32 = 1;
const EXIT_USAGE: i32 = 2;

struct CompareWriteOutput<'a, W: Write> {
    writer: &'a mut W,
    source: &'a [u8],
    pos: usize,
    matched: bool,
    last_newline: bool,
    error: Option<io::Error>,
}

impl<'a, W: Write> CompareWriteOutput<'a, W> {
    fn new(writer: &'a mut W, source: &'a str) -> Self {
        Self {
            writer,
            source: source.as_bytes(),
            pos: 0,
            matched: true,
            last_newline: false,
            error: None,
        }
    }

    fn finish(mut self) -> io::Result<bool> {
        if let Some(err) = self.error.take() {
            return Err(err);
        }
        self.writer.flush()?;
        Ok(!(self.matched && self.pos == self.source.len()))
    }
}

impl<W: Write> Output for CompareWriteOutput<'_, W> {
    fn push_str(&mut self, s: &str) {
        if self.error.is_some() {
            return;
        }
        let bytes = s.as_bytes();
        if self.matched {
            if let Some(end) = self.pos.checked_add(bytes.len()) {
                if end > self.source.len() || &self.source[self.pos..end] != bytes {
                    self.matched = false;
                } else {
                    self.pos = end;
                }
            } else {
                self.matched = false;
            }
        }
        self.last_newline = s.ends_with('\n');
        if let Err(err) = self.writer.write_all(bytes) {
            self.error = Some(err);
        }
    }

    fn push_char(&mut self, ch: char) {
        let mut buf = [0u8; 4];
        let s = ch.encode_utf8(&mut buf);
        self.push_str(s);
    }

    fn reserve(&mut self, _additional: usize) {}

    fn ends_with_newline(&self) -> bool {
        self.last_newline
    }
}

struct Cli {
    files: Vec<String>,
    fix: bool,
}

#[derive(Debug)]
enum CliExit {
    Error(String),
}

#[derive(Debug)]
struct FilePlan {
    path: PathBuf,
    options: FormatOptions,
}

#[derive(Debug)]
struct FileError {
    path: PathBuf,
    message: String,
    kind: FileErrorKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FileErrorKind {
    Parse,
    Io,
}

impl FileError {
    fn parse(path: PathBuf, err: ParseError) -> Self {
        Self {
            path,
            message: err.to_string(),
            kind: FileErrorKind::Parse,
        }
    }

    fn io(path: PathBuf, err: io::Error) -> Self {
        Self {
            path,
            message: err.to_string(),
            kind: FileErrorKind::Io,
        }
    }
}

fn report_errors(errors: &[FileError]) {
    let mut printed_parse = false;
    let mut printed_other = false;
    for error in errors {
        match error.kind {
            FileErrorKind::Parse => {
                if !printed_parse {
                    eprintln!("Invalid json files:");
                    printed_parse = true;
                }
                eprintln!("{}: {}", error.path.display(), error.message);
            }
            FileErrorKind::Io => {
                if !printed_other {
                    eprintln!("Errors:");
                    printed_other = true;
                }
                eprintln!("{}: {}", error.path.display(), error.message);
            }
        }
    }
}

struct Timing {
    enabled: bool,
    last: Instant,
    records: Vec<(&'static str, Duration)>,
}

impl Timing {
    fn new() -> Self {
        let enabled = matches!(std::env::var("JSON5_FMT_TIMING"), Ok(val) if val == "1");
        Self {
            enabled,
            last: Instant::now(),
            records: Vec::new(),
        }
    }

    fn mark(&mut self, label: &'static str) {
        if !self.enabled {
            return;
        }
        let now = Instant::now();
        let duration = now.saturating_duration_since(self.last);
        self.records.push((label, duration));
        self.last = now;
    }

    fn record(&mut self, label: &'static str, duration: Duration) {
        if !self.enabled {
            return;
        }
        self.records.push((label, duration));
    }

    fn reset(&mut self) {
        self.last = Instant::now();
    }

    fn report(&self) {
        if !self.enabled {
            return;
        }
        for (label, duration) in &self.records {
            eprintln!("timing {label}: {:.3} ms", duration.as_secs_f64() * 1000.0);
        }
    }
}

fn main() {
    let mut timing = Timing::new();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cli = match parse_args(args) {
        Ok(cli) => cli,
        Err(CliExit::Error(message)) => {
            eprintln!("{}", message);
            print_usage();
            exit(EXIT_USAGE);
        }
    };
    timing.mark("parse_args");

    if cli.files.is_empty() {
        print_usage();
        exit(EXIT_USAGE);
    }

    let code = if cli.fix {
        format_files(&cli.files, &mut timing)
    } else {
        check_files(&cli.files, &mut timing)
    };
    timing.mark("done");
    timing.report();
    exit(code);
}

fn maybe_prewarm_parallel(use_parallel: bool, timing: &mut Timing) {
    if !use_parallel {
        return;
    }
    if matches!(
        std::env::var("JSON5_FMT_DISABLE_PREWARM"),
        Ok(val) if val == "1"
    ) {
        return;
    }

    let start = Instant::now();
    let _ = rayon::current_num_threads();
    let _ = check(r#"{"__warmup":0}"#, Some(FormatOptions::json()));
    timing.record("prewarm", start.elapsed());
    timing.reset();
}

fn parse_args<I>(args: I) -> Result<Cli, CliExit>
where
    I: IntoIterator<Item = String>,
{
    let mut files = Vec::new();
    let mut fix = false;
    for arg in args {
        match arg.as_str() {
            "--fix" => fix = true,
            _ => {
                if arg.starts_with('-') {
                    return Err(CliExit::Error(format!("Unknown option: {}", arg)));
                }
                files.push(arg);
            }
        }
    }

    Ok(Cli { files, fix })
}

fn print_usage() {
    eprintln!("Usage: json5-fmt [--fix] <files...>");
}

fn check_files(patterns: &[String], timing: &mut Timing) -> i32 {
    let files = collect_files(patterns);
    if files.is_empty() {
        eprintln!("No files found");
        return EXIT_USAGE;
    }
    timing.mark("collect_files");

    let plans = build_file_plans(&files);
    timing.mark("resolve_config");

    let use_parallel = files.len() > 64;
    maybe_prewarm_parallel(use_parallel, timing);

    let results: Vec<(usize, Result<bool, FileError>)> = if use_parallel {
        plans
            .par_iter()
            .enumerate()
            .map(|(idx, plan)| (idx, check_plan(plan)))
            .collect()
    } else {
        plans
            .iter()
            .enumerate()
            .map(|(idx, plan)| (idx, check_plan(plan)))
            .collect()
    };
    timing.mark("check");

    let mut file_errors = Vec::new();
    let mut valid = Vec::new();
    let mut needs_fix = Vec::new();

    let mut ordered = results;
    ordered.sort_by_key(|(idx, _)| *idx);
    for (idx, result) in ordered {
        match result {
            Ok(true) => valid.push(plans[idx].path.clone()),
            Ok(false) => needs_fix.push(plans[idx].path.clone()),
            Err(error) => file_errors.push(error),
        }
    }

    if !file_errors.is_empty() {
        report_errors(&file_errors);
    }

    println!("Valid:");
    for path in &valid {
        println!("{}", path.display());
    }
    println!();
    println!("Needs fix:");
    for path in &needs_fix {
        println!("{}", path.display());
    }

    if file_errors.is_empty() && needs_fix.is_empty() {
        EXIT_SUCCESS
    } else {
        EXIT_FAILURE
    }
}

fn check_plan(plan: &FilePlan) -> Result<bool, FileError> {
    let mmap = read_file_mmap(&plan.path)
        .map_err(|err| FileError::io(plan.path.clone(), err))?;
    let content = mmap_to_str(&mmap)
        .map_err(|err| FileError::io(plan.path.clone(), err))?;
    let formatted = check(content, Some(plan.options.clone()))
        .map_err(|err| FileError::parse(plan.path.clone(), err))?;
    Ok(formatted)
}

fn read_file_mmap(path: &Path) -> io::Result<Mmap> {
    let file = File::open(path)?;
    // Safety: mapping a read-only file; we do not mutate through the mapping.
    unsafe { Mmap::map(&file) }
}

fn mmap_to_str(mmap: &Mmap) -> io::Result<&str> {
    std::str::from_utf8(mmap).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))
}

fn atomic_write_stream<F>(path: &Path, write: F) -> std::io::Result<bool>
where
    F: FnOnce(&mut File) -> std::io::Result<bool>,
{
    let file_name = path
        .file_name()
        .ok_or_else(|| std::io::Error::other("Invalid file name"))?;
    let mut attempt = 0u32;
    loop {
        let mut temp_name = OsString::from(file_name);
        temp_name.push(format!(".json5-fmt.{}.tmp", attempt));
        let temp_path = path.with_file_name(temp_name);

        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path);

        match file {
            Ok(mut file) => {
                let result = write(&mut file);
                let changed = match result {
                    Ok(changed) => changed,
                    Err(err) => {
                        let _ = std::fs::remove_file(&temp_path);
                        return Err(err);
                    }
                };
                if let Ok(metadata) = std::fs::metadata(path) {
                    let _ = std::fs::set_permissions(&temp_path, metadata.permissions());
                }
                if changed {
                    let rename_result = std::fs::rename(&temp_path, path);
                    if rename_result.is_err() {
                        let _ = std::fs::remove_file(&temp_path);
                    }
                    return rename_result.map(|_| true);
                }
                let _ = std::fs::remove_file(&temp_path);
                return Ok(false);
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {
                attempt = attempt.saturating_add(1);
                if attempt > 1024 {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::AlreadyExists,
                        "Too many temporary files",
                    ));
                }
            }
            Err(err) => return Err(err),
        }
    }
}

fn format_files(patterns: &[String], timing: &mut Timing) -> i32 {
    let files = collect_files(patterns);
    if files.is_empty() {
        eprintln!("No files found");
        return EXIT_USAGE;
    }
    timing.mark("collect_files");

    let plans = build_file_plans(&files);
    timing.mark("resolve_config");

    let use_parallel = files.len() > 64;
    maybe_prewarm_parallel(use_parallel, timing);

    let check_results: Vec<(usize, Result<bool, FileError>)> = if use_parallel {
        plans
            .par_iter()
            .enumerate()
            .map(|(idx, plan)| (idx, check_plan(plan)))
            .collect()
    } else {
        plans
            .iter()
            .enumerate()
            .map(|(idx, plan)| (idx, check_plan(plan)))
            .collect()
    };
    timing.mark("check");

    let mut ordered = check_results;
    ordered.sort_by_key(|(idx, _)| *idx);

    let mut file_errors = Vec::new();
    let mut to_fix = Vec::new();
    for (idx, result) in ordered {
        match result {
            Ok(true) => {}
            Ok(false) => to_fix.push(idx),
            Err(error) => file_errors.push(error),
        }
    }

    if !file_errors.is_empty() {
        report_errors(&file_errors);
        return EXIT_FAILURE;
    }

    let format_results: Vec<(usize, Result<bool, FileError>)> = if use_parallel {
        to_fix
            .par_iter()
            .map(|&idx| (idx, format_plan(&plans[idx])))
            .collect()
    } else {
        to_fix
            .iter()
            .map(|&idx| (idx, format_plan(&plans[idx])))
            .collect()
    };
    timing.mark("format");

    let mut ordered_format = format_results;
    ordered_format.sort_by_key(|(idx, _)| *idx);

    let mut changed = Vec::new();
    let mut format_errors = Vec::new();
    for (idx, result) in ordered_format {
        match result {
            Ok(true) => changed.push(plans[idx].path.clone()),
            Ok(false) => {}
            Err(error) => format_errors.push(error),
        }
    }

    if !format_errors.is_empty() {
        report_errors(&format_errors);
        return EXIT_FAILURE;
    }

    for path in changed {
        println!("{}", path.display());
    }
    EXIT_SUCCESS
}

fn format_plan(plan: &FilePlan) -> Result<bool, FileError> {
    let mmap = read_file_mmap(&plan.path)
        .map_err(|err| FileError::io(plan.path.clone(), err))?;
    let content = mmap_to_str(&mmap)
        .map_err(|err| FileError::io(plan.path.clone(), err))?;
    let changed = atomic_write_stream(&plan.path, |file| {
        let mut writer = BufWriter::new(file);
        let output = CompareWriteOutput::new(&mut writer, content);
        let output = format_with_output(content, Some(plan.options.clone()), output)
            .map_err(|err| io::Error::new(std::io::ErrorKind::InvalidData, err.to_string()))?;
        output.finish()
    })
    .map_err(|err| FileError::io(plan.path.clone(), err))?;
    Ok(changed)
}

fn collect_files(patterns: &[String]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut seen = BTreeSet::new();

    let mut push_unique = |path: PathBuf| {
        if seen.insert(path.clone()) {
            files.push(path);
        }
    };

    for pattern in patterns {
        let path = PathBuf::from(pattern);
        if path.is_file() && is_json(&path) {
            push_unique(path);
        } else if path.is_dir() {
            let mut needs_walk = false;
            if let Ok(read_dir) = std::fs::read_dir(&path) {
                for entry in read_dir.filter_map(|e| e.ok()) {
                    let entry_path = entry.path();
                    let file_type = match entry.file_type() {
                        Ok(ft) => ft,
                        Err(_) => {
                            needs_walk = true;
                            break;
                        }
                    };
                    if file_type.is_dir() {
                        needs_walk = true;
                        break;
                    }
                    if file_type.is_file() && is_json(&entry_path) {
                        push_unique(entry_path);
                    }
                }
            } else {
                needs_walk = true;
            }

            if needs_walk {
                for entry in WalkDir::new(&path).into_iter().filter_map(|e| e.ok()) {
                    let entry_path = entry.path();
                    if entry.file_type().is_file() && is_json(entry_path) {
                        push_unique(entry_path.to_path_buf());
                    }
                }
            }
        } else if let Ok(glob_iter) = glob::glob(pattern) {
            for entry in glob_iter.filter_map(|e| e.ok()) {
                if entry.is_file() && is_json(&entry) {
                    push_unique(entry);
                }
            }
        }
    }

    files
}

fn build_file_plans(files: &[PathBuf]) -> Vec<FilePlan> {
    let mut cache = HashMap::new();
    files
        .iter()
        .map(|path| FilePlan {
            path: path.clone(),
            options: resolve_options(path, &mut cache),
        })
        .collect()
}

fn resolve_options(
    path: &Path,
    cache: &mut HashMap<PathBuf, Option<FormatterConfig>>,
) -> FormatOptions {
    let parser_options = match path.extension().and_then(|e| e.to_str()) {
        Some("json") => ParserOptions::json(),
        Some("jsonc") => ParserOptions::jsonc(),
        Some("jsona") => ParserOptions::jsona(),
        Some("json5") => ParserOptions::json5(),
        _ => ParserOptions::json5(),
    };

    let formatter_config =
        discover_formatter_config(path.parent().unwrap_or(Path::new(".")), cache);

    FormatOptions {
        parser_options,
        formatter_config,
    }
}

fn discover_formatter_config(
    dir: &Path,
    cache: &mut HashMap<PathBuf, Option<FormatterConfig>>,
) -> FormatterConfig {
    let mut current = dir.to_path_buf();
    let mut visited = Vec::new();

    loop {
        if let Some(cached) = cache.get(&current).cloned() {
            let config = cached.clone().unwrap_or_default();
            for path in visited {
                cache.insert(path, cached.clone());
            }
            return config;
        }

        if let Some(config) = FormatterConfig::from_dir(&current) {
            let config = Some(config);
            let resolved = config.clone().unwrap_or_default();
            cache.insert(current.clone(), config.clone());
            for path in visited {
                cache.insert(path, config.clone());
            }
            return resolved;
        }

        visited.push(current.clone());
        match current.parent() {
            Some(parent) => current = parent.to_path_buf(),
            None => break,
        }
    }

    for path in visited {
        cache.insert(path, None);
    }

    FormatterConfig::default()
}

fn is_json(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| matches!(e, "json" | "jsonc" | "json5" | "jsona"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_collect_files_dedup() {
        let base = std::env::temp_dir().join(format!("json5_fmt_cli_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();

        let json_path = base.join("one.json");
        let other_path = base.join("two.txt");
        fs::write(&json_path, "{}").unwrap();
        fs::write(&other_path, "x").unwrap();

        let patterns = vec![
            base.to_string_lossy().to_string(),
            json_path.to_string_lossy().to_string(),
        ];
        let files = collect_files(&patterns);

        assert_eq!(files.len(), 1);
        assert_eq!(files[0], json_path);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn test_collect_files_recursive() {
        let base = std::env::temp_dir().join(format!(
            "json5_fmt_cli_test_recursive_{}",
            std::process::id()
        ));
        let nested = base.join("nested");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&nested).unwrap();

        let json_path = nested.join("one.json");
        fs::write(&json_path, "{}").unwrap();

        let patterns = vec![base.to_string_lossy().to_string()];
        let files = collect_files(&patterns);

        assert_eq!(files.len(), 1);
        assert_eq!(files[0], json_path);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn test_parse_args_fix_and_files() {
        let cli = parse_args(vec!["--fix".into(), "a.json".into()]).unwrap();
        assert!(cli.fix);
        assert_eq!(cli.files, vec!["a.json"]);
    }

    #[test]
    fn test_parse_args_unknown_option() {
        let result = parse_args(vec!["--nope".into()]);
        assert!(matches!(result, Err(CliExit::Error(_))));
    }

    #[test]
    fn test_parse_args_no_fix() {
        let cli = parse_args(vec!["a.json".into(), "b.json".into()]).unwrap();
        assert!(!cli.fix);
        assert_eq!(cli.files, vec!["a.json", "b.json"]);
    }

    #[test]
    fn test_prewarm_parallel_no_panic() {
        let mut timing = Timing::new();
        maybe_prewarm_parallel(true, &mut timing);
    }
}
