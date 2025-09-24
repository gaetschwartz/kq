/// Integration tests for KDL Query Language specification compliance
/// Based on the official KQL specification: https://github.com/kdl-org/kdl/blob/main/QUERY-SPEC.md

use kq::{KqEngine, Result};

const TEST_KDL: &str = r#"
package {
    name "my-package"
    version "1.0.0"
    dependencies platform="windows" path="./windows-deps" {
        winapi "1.0.0" fork_path="./crates/my-winapi-fork"
        kernel32 "0.3.0"
    }
    dependencies platform="linux" {
        libc "0.2.0"
    }
    dependencies {
        serde "1.0.0" dev=#true
        tokio "1.0.0"
        miette "2.0.0" integrity=(sri)sha512-deadbeef
    }
    build-dependencies {
        cc "1.0.0"
    }
}

metadata license="MIT OR Apache-2.0" description="A test package for KQL" {
    authors "John Doe <john@example.com>" "Jane Smith <jane@example.com>"
}

(test)test-node "test-value" {
    child-node 42 prop="value"
    (special)typed-child "typed-value"
}

workspace {
    members "crate1" "crate2" "crate3"
}

// Examples for various query types
top-level-1 "value1"
top-level-2 "value2" flag=#true
top-level-3 42 tag="example"
"#;

fn create_engine() -> Result<KqEngine> {
    KqEngine::from_str(TEST_KDL)
}

#[test]
fn test_simple_node_selection() {
    let engine = create_engine().unwrap();

    // Basic node selection
    let result = engine.query("package").unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result.nodes()[0].name().value(), "package");

    let result = engine.query("metadata").unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result.nodes()[0].name().value(), "metadata");
}

#[test]
fn test_top_selector() {
    let engine = create_engine().unwrap();

    // top() should return all top-level nodes
    let result = engine.query("top()").unwrap();

    // Should have: package, metadata, test-node, workspace, top-level-1, top-level-2, top-level-3
    assert!(result.len() >= 7, "Expected at least 7 top-level nodes, got {}", result.len());

    // Verify some expected top-level nodes are present
    let names: Vec<&str> = result.nodes().iter().map(|n| n.name().value()).collect();
    assert!(names.contains(&"package"));
    assert!(names.contains(&"metadata"));
    assert!(names.contains(&"workspace"));
}

#[test]
fn test_all_elements_selector() {
    let engine = create_engine().unwrap();

    // [] should select all elements at the current level
    let result = engine.query("[]").unwrap();

    // Should match all top-level nodes
    assert!(result.len() >= 7, "Expected at least 7 elements, got {}", result.len());
}

#[test]
fn test_child_selector() {
    let engine = create_engine().unwrap();

    // Direct child selection: parent > child
    let result = engine.query("package > dependencies").unwrap();
    assert_eq!(result.len(), 3, "Expected 3 dependencies nodes");

    for node in result.nodes() {
        assert_eq!(node.name().value(), "dependencies");
    }

    // Test with specific child
    let result = engine.query("package > name").unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result.nodes()[0].name().value(), "name");
}

#[test]
fn test_descendant_selector() {
    let engine = create_engine().unwrap();

    // Descendant selection: parent >> descendant
    let result = engine.query("package >> name").unwrap();
    assert!(result.len() >= 1, "Should find at least one 'name' descendant");

    // All results should be named "name"
    for node in result.nodes() {
        assert_eq!(node.name().value(), "name");
    }

    // Test deeper nesting
    let result = engine.query("package >> winapi").unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result.nodes()[0].name().value(), "winapi");
}

#[test]
fn test_property_existence() {
    let engine = create_engine().unwrap();

    // CRITICAL TEST: This is the failing case from the user
    // dependencies[platform] should find nodes named "dependencies" that have a "platform" property
    let result = engine.query("dependencies[platform]").unwrap();

    // Should find 2 dependencies nodes with platform property (windows and linux)
    assert_eq!(result.len(), 2, "Expected 2 dependencies with platform property, got {}", result.len());

    // Both should be dependencies nodes
    for node in result.nodes() {
        assert_eq!(node.name().value(), "dependencies");
        assert!(node.get("platform").is_some(), "Node should have platform property");
    }

    // Alternative syntax with prop()
    let result = engine.query("dependencies[prop(\"platform\")]").unwrap();
    assert_eq!(result.len(), 2, "prop() syntax should work the same");
}

#[test]
fn test_property_value_comparison() {
    let engine = create_engine().unwrap();

    // Property value exact match
    let result = engine.query("dependencies[platform = \"windows\"]").unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result.nodes()[0].get("platform").unwrap().as_string().unwrap(), "windows");

    // Alternative syntax
    let result = engine.query("dependencies[prop(\"platform\") = \"linux\"]").unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result.nodes()[0].get("platform").unwrap().as_string().unwrap(), "linux");
}

#[test]
fn test_value_accessor() {
    let engine = create_engine().unwrap();

    // Select nodes with values using [val()]
    let result = engine.query("top-level-1[val()]").unwrap();
    assert_eq!(result.len(), 1);

    // Select by specific value
    let result = engine.query("top-level-1[val() = \"value1\"]").unwrap();
    assert_eq!(result.len(), 1);

    // Select by numeric value
    let result = engine.query("top-level-3[val() = 42]").unwrap();
    assert_eq!(result.len(), 1);
}

#[test]
fn test_type_annotation_matcher() {
    let engine = create_engine().unwrap();

    // Select nodes with specific type annotation
    let result = engine.query("(test)").unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result.nodes()[0].name().value(), "test-node");

    // Select any typed node
    let result = engine.query("()").unwrap();
    assert!(result.len() >= 1, "Should find at least one typed node");

    // All results should have type annotations
    for node in result.nodes() {
        assert!(node.ty().is_some(), "Node should have a type annotation");
    }
}

#[test]
fn test_name_accessor() {
    let engine = create_engine().unwrap();

    // Select by name
    let result = engine.query("[name() = \"package\"]").unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result.nodes()[0].name().value(), "package");
}

#[test]
fn test_combined_selectors() {
    let engine = create_engine().unwrap();

    // Multiple selectors with ||
    let result = engine.query("package || metadata").unwrap();
    assert_eq!(result.len(), 2);

    let names: Vec<&str> = result.nodes().iter().map(|n| n.name().value()).collect();
    assert!(names.contains(&"package"));
    assert!(names.contains(&"metadata"));
}

#[test]
fn test_complex_chains() {
    let engine = create_engine().unwrap();

    // Complex chain: top() > package > dependencies[platform] > winapi
    let result = engine.query("top() > package > dependencies[platform] > winapi").unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result.nodes()[0].name().value(), "winapi");

    // Chain with descendant: package >> winapi
    let result = engine.query("package >> winapi").unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result.nodes()[0].name().value(), "winapi");
}

#[test]
fn test_string_comparison_operators() {
    let engine = create_engine().unwrap();

    // Starts with
    let result = engine.query("metadata[license ^= \"MIT\"]").unwrap();
    assert_eq!(result.len(), 1);

    // Ends with
    let result = engine.query("metadata[license $= \"2.0\"]").unwrap();
    assert_eq!(result.len(), 1);

    // Contains
    let result = engine.query("metadata[license *= \"Apache\"]").unwrap();
    assert_eq!(result.len(), 1);
}

#[test]
fn test_numeric_comparisons() {
    let engine = create_engine().unwrap();

    // Greater than
    let result = engine.query("top-level-3[val() > 40]").unwrap();
    assert_eq!(result.len(), 1);

    // Less than
    let result = engine.query("top-level-3[val() < 50]").unwrap();
    assert_eq!(result.len(), 1);

    // Equal
    let result = engine.query("top-level-3[val() = 42]").unwrap();
    assert_eq!(result.len(), 1);
}

#[test]
fn test_boolean_properties() {
    let engine = create_engine().unwrap();

    // Boolean property existence
    let result = engine.query("[dev]").unwrap();
    assert!(result.len() >= 1, "Should find nodes with dev property");

    // Boolean property value
    let result = engine.query("[dev = true]").unwrap();
    assert!(result.len() >= 1, "Should find nodes with dev=true");
}

#[test]
fn test_error_cases() {
    let engine = create_engine().unwrap();

    // Empty query should error
    assert!(engine.query("").is_err());

    // Invalid syntax should error
    assert!(engine.query("package >>").is_err());
    assert!(engine.query("[").is_err());
}

#[test]
fn test_sibling_selectors() {
    let engine = create_engine().unwrap();

    // Note: Sibling selectors are complex to test without knowing exact document structure
    // These tests may need adjustment based on implementation details

    // Immediate sibling: node + next_sibling
    // This is hard to test without specific sibling relationships in our test data

    // Following siblings: node ++ following_siblings
    // Similar issue - would need a document with known sibling structure

    // For now, just verify the queries parse correctly
    assert!(engine.query("top-level-1 + top-level-2").is_ok());
    assert!(engine.query("top-level-1 ++ top-level-2").is_ok());
}

#[test]
fn test_edge_cases() {
    let engine = create_engine().unwrap();

    // Empty results
    let result = engine.query("nonexistent").unwrap();
    assert_eq!(result.len(), 0);

    // Complex property matching
    let result = engine.query("dependencies[platform][path]").unwrap();
    assert!(result.len() >= 1, "Should find dependencies with both platform and path properties");
}

// Integration test using the actual example file mentioned by the user
#[test]
fn test_user_example_file() {
    let engine = KqEngine::from_file("examples/Cargo.kdl").unwrap();

    // This is the specific failing case the user mentioned
    let result = engine.query("dependencies[platform]").unwrap();

    // The Cargo.kdl file should have at least one dependencies node with platform property
    assert!(result.len() >= 1, "Should find at least one dependencies node with platform property");

    for node in result.nodes() {
        assert_eq!(node.name().value(), "dependencies");
        assert!(node.get("platform").is_some(), "Node should have platform property");
    }
}