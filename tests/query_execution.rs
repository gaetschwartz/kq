use kq::{query::QueryResult, KqEngine};

const SAMPLE_KDL: &str = r#"
config {
    name "my-app"
    version "1.0.0"
    database {
        host "localhost"
        port 5432
    }
}

environment "development" {
    debug "true"
    log_level "debug"
}

users {
    user "alice" {
        role "admin"
        email "alice@example.com"
    }
}

node1 "value1" prop="test"
node2 42 enabled="true"
"#;

#[test]
fn test_simple_node_queries() {
    let engine = KqEngine::from_str(SAMPLE_KDL).unwrap();

    // Test basic node selection
    let result = engine.query(".config").unwrap();
    match result {
        QueryResult::Nodes(nodes) => {
            assert_eq!(nodes.len(), 1);
            assert_eq!(nodes[0].name().value(), "config");
        }
        _ => panic!("Expected nodes result"),
    }

    // Test nonexistent node
    let result = engine.query(".nonexistent").unwrap();
    match result {
        QueryResult::Nodes(nodes) => {
            assert!(nodes.is_empty());
        }
        _ => panic!("Expected empty nodes result"),
    }
}

#[test]
fn test_all_nodes_query() {
    let engine = KqEngine::from_str(SAMPLE_KDL).unwrap();

    let result = engine.query(".*").unwrap();
    match result {
        QueryResult::Nodes(nodes) => {
            // Should return all top-level nodes
            let node_names: Vec<_> = nodes.iter().map(|n| n.name().value()).collect();
            assert!(node_names.contains(&"config"));
            assert!(node_names.contains(&"environment"));
            assert!(node_names.contains(&"users"));
        }
        _ => panic!("Expected nodes result"),
    }
}

#[test]
fn test_property_queries() {
    let engine = KqEngine::from_str(SAMPLE_KDL).unwrap();

    // Test property access
    let result = engine.query(".config.name").unwrap();
    match result {
        QueryResult::Values(values) => {
            assert_eq!(values.len(), 1);
        }
        _ => panic!("Expected values result"),
    }
}

#[test]
fn test_query_result_properties() {
    let engine = KqEngine::from_str(SAMPLE_KDL).unwrap();

    // Test empty result
    let result = engine.query(".nonexistent").unwrap();
    assert!(result.is_empty());
    assert_eq!(result.len(), 0);

    // Test non-empty result
    let result = engine.query(".config").unwrap();
    assert!(!result.is_empty());
    assert_eq!(result.len(), 1);
}

#[test]
fn test_malformed_queries() {
    let engine = KqEngine::from_str(SAMPLE_KDL).unwrap();

    // Test queries that should fail
    let invalid_queries = vec!["", "no_dot", ".", ".node["];

    for query in invalid_queries {
        let result = engine.query(query);
        assert!(result.is_err(), "Query '{}' should have failed", query);
    }
}
