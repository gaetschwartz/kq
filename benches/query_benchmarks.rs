#![allow(clippy::redundant_closure)]
use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};
use kdl::{KdlDocument, KdlEntry, KdlNode, KdlValue};
use kq::{
    KqEngine,
    output::{OutputFormat, format_output},
};
use std::io::sink;

// Generate test data
fn create_small_document() -> KdlDocument {
    r#"
        config {
            name "test-app"
            version "1.0.0"
            database {
                host "localhost"
                port 5432
            }
        }
        environment "dev" {
            debug true
        }
    "#
    .parse()
    .unwrap()
}

fn create_medium_document() -> KdlDocument {
    let mut doc = KdlDocument::new();

    for i in 0..100 {
        let mut node = KdlNode::new(format!("node_{}", i));
        node.entries_mut()
            .push(KdlEntry::new(KdlValue::String(format!("value_{}", i))));

        if i % 10 == 0 {
            let mut child_doc = kdl::KdlDocument::new();
            for j in 0..5 {
                let child_node = KdlNode::new(format!("child_{}", j));
                child_doc.nodes_mut().push(child_node);
            }
            node.set_children(child_doc);
        }

        doc.nodes_mut().push(node);
    }

    doc
}

fn create_large_document() -> KdlDocument {
    let mut doc = KdlDocument::new();

    for i in 0..1000 {
        let mut node = KdlNode::new(format!("node_{}", i));

        // Add multiple properties
        for j in 0..5 {
            let mut entry = KdlEntry::new(KdlValue::String(format!("value_{}_{}", i, j)));
            entry.set_name(Some(
                kdl::KdlIdentifier::parse(&format!("prop_{}", j)).unwrap(),
            ));
            node.entries_mut().push(entry);
        }

        doc.nodes_mut().push(node);
    }

    doc
}

fn bench_query_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("query_parsing");

    let queries = vec![
        (".node", "simple_node"),
        (".node.property", "node_property"),
        (".*", "all_nodes"),
        (".node[0]", "array_index"),
        (r#".node["name"]"#, "named_argument"),
        (r#".node[enabled=true]"#, "filter_property"),
        (".config.database.host", "nested_query"),
    ];

    for (query, name) in queries {
        group.bench_with_input(BenchmarkId::new("parse", name), &query, |b, query| {
            b.iter(|| kq::query::parse(query))
        });
    }

    group.finish();
}

fn bench_engine_creation(c: &mut Criterion) {
    let mut group = c.benchmark_group("engine_creation");

    group.bench_function("small_document", |b| {
        b.iter_batched(
            || create_small_document(),
            |doc| KqEngine::new(doc),
            BatchSize::SmallInput,
        )
    });

    group.bench_function("medium_document", |b| {
        b.iter_batched(
            || create_medium_document(),
            |doc| KqEngine::new(doc),
            BatchSize::SmallInput,
        )
    });

    group.bench_function("large_document", |b| {
        b.iter_batched(
            || create_large_document(),
            |doc| KqEngine::new(doc),
            BatchSize::SmallInput,
        )
    });

    group.finish();
}

fn bench_simple_queries(c: &mut Criterion) {
    let mut group = c.benchmark_group("simple_queries");

    let small_engine = KqEngine::new(create_small_document());
    let medium_engine = KqEngine::new(create_medium_document());
    let large_engine = KqEngine::new(create_large_document());

    group.bench_function("small_doc_specific_node", |b| {
        b.iter(|| small_engine.query(".config"))
    });

    group.bench_function("small_doc_all_nodes", |b| {
        b.iter(|| small_engine.query(".*"))
    });

    group.bench_function("medium_doc_specific_node", |b| {
        b.iter(|| medium_engine.query(".node_50"))
    });

    group.bench_function("medium_doc_all_nodes", |b| {
        b.iter(|| medium_engine.query(".*"))
    });

    group.bench_function("large_doc_specific_node", |b| {
        b.iter(|| large_engine.query(".node_500"))
    });

    group.bench_function("large_doc_all_nodes", |b| {
        b.iter(|| large_engine.query(".*"))
    });

    group.finish();
}

fn bench_output_formatting(c: &mut Criterion) {
    let mut group = c.benchmark_group("output_formatting");

    let engine = KqEngine::new(create_medium_document());
    let result = engine.query(".*").unwrap();

    let formats = vec![
        (OutputFormat::Json, "json"),
        (OutputFormat::Yaml, "yaml"),
        (OutputFormat::Kdl, "kdl"),
    ];

    for (format, name) in formats {
        group.bench_with_input(BenchmarkId::new("format", name), &format, |b, format| {
            b.iter_batched(
                || result.clone(),
                |result| {
                    let mut sink = sink();
                    format_output(result, *format, &mut sink)
                },
                BatchSize::SmallInput,
            )
        });
    }

    group.finish();
}

fn bench_end_to_end(c: &mut Criterion) {
    let mut group = c.benchmark_group("end_to_end");

    group.bench_function("parse_and_query_small", |b| {
        b.iter_batched(
            || create_small_document(),
            |doc| {
                let engine = KqEngine::new(doc);
                engine.query(".config")
            },
            BatchSize::SmallInput,
        )
    });

    group.bench_function("parse_and_query_medium", |b| {
        b.iter_batched(
            || create_medium_document(),
            |doc| {
                let engine = KqEngine::new(doc);
                engine.query(".node_50")
            },
            BatchSize::SmallInput,
        )
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_query_parsing,
    bench_engine_creation,
    bench_simple_queries,
    bench_output_formatting,
    bench_end_to_end
);

criterion_main!(benches);
