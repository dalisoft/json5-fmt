use criterion::{black_box, criterion_group, criterion_main, Criterion};
use json5_fmt_core::{format, FormatOptions};

fn benchmark_format_json(c: &mut Criterion) {
    let input = r#"{"name":"test","version":"1.0.0","dependencies":{"lodash":"^4.17.21","react":"^18.0.0"}}"#;

    c.bench_function("format json", |b| {
        b.iter(|| format(black_box(input), Some(FormatOptions::json())).unwrap())
    });
}

fn benchmark_format_json5(c: &mut Criterion) {
    let input =
        r#"{name:'test',version:'1.0.0',dependencies:{lodash:'^4.17.21',react:'^18.0.0',}}"#;

    c.bench_function("format json5", |b| {
        b.iter(|| format(black_box(input), Some(FormatOptions::json5())).unwrap())
    });
}

fn benchmark_format_with_comments(c: &mut Criterion) {
    let input = r#"
{
  // Package information
  "name": "test",
  "version": "1.0.0",
  /* Dependencies */
  "dependencies": {
    "lodash": "^4.17.21",
    "react": "^18.0.0"
  }
}
"#;

    c.bench_function("format jsonc", |b| {
        b.iter(|| format(black_box(input), Some(FormatOptions::jsonc())).unwrap())
    });
}

fn benchmark_large_object(c: &mut Criterion) {
    let mut input = String::from("{");
    for i in 0..100 {
        if i > 0 {
            input.push(',');
        }
        input.push_str(&format!("\"key{}\":\"value{}\"", i, i));
    }
    input.push('}');

    c.bench_function("format large object", |b| {
        b.iter(|| format(black_box(&input), Some(FormatOptions::json())).unwrap())
    });
}

criterion_group!(
    benches,
    benchmark_format_json,
    benchmark_format_json5,
    benchmark_format_with_comments,
    benchmark_large_object
);
criterion_main!(benches);
