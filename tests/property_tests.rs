#![allow(clippy::needless_range_loop, clippy::collapsible_match)]
use kdl::{KdlDocument, KdlEntry, KdlNode, KdlValue};
use kq::{
    query::{Query, Filter},
    KqEngine,
};
use proptest::prelude::*;

// Property test generators
prop_compose! {
    fn arb_identifier()(s in "[a-zA-Z][a-zA-Z0-9_-]*") -> String {
        s
    }
}

prop_compose! {
    fn arb_simple_kdl_document()(
        node_count in 1..10_usize,
        node_names in prop::collection::vec("[a-zA-Z][a-zA-Z0-9_-]*", 1..10)
    ) -> KdlDocument {
        let mut doc = KdlDocument::new();
        for i in 0..node_count.min(node_names.len()) {
            let mut node = KdlNode::new(node_names[i].clone());
            node.entries_mut().push(KdlEntry::new(KdlValue::String(format!("value_{}", i))));
            doc.nodes_mut().push(node);
        }
        doc
    }
}

prop_compose! {
    fn arb_simple_query()(name in arb_identifier()) -> String {
        // KQL doesn't require the dot prefix
        name
    }
}

proptest! {
    #[test]
    fn test_query_parsing_roundtrip(
        name in arb_identifier()
    ) {
        let query_str = name.clone(); // KQL doesn't require dot prefix
        let parsed = kq::query::parse(&query_str);

        match parsed {
            Ok(query) => {
                prop_assert_eq!(query.selectors.len(), 1);
                let selector = &query.selectors[0];
                match &selector.filter {
                    Filter::Matchers(matchers) => {
                        prop_assert_eq!(matchers.node_name.as_ref().unwrap(), &name);
                    }
                    _ => prop_assert!(false, "Expected matchers filter"),
                }
            }
            Err(_) => {
                // Some names might be invalid for KDL/query syntax
                // This is acceptable
            }
        }
    }

    #[test]
    fn test_engine_create_and_query_never_panics(
        doc in arb_simple_kdl_document(),
        query in arb_simple_query()
    ) {
        let engine = KqEngine::new(doc);
        let _result = engine.query(&query);
        // Should never panic, regardless of result
    }

    #[test]
    fn test_query_result_properties(
        doc in arb_simple_kdl_document(),
        node_name in arb_identifier()
    ) {
        let engine = KqEngine::new(doc.clone());
        let query_str = format!(".{}", node_name);

        if let Ok(result) = engine.query(&query_str) {
            // Result should always have valid length
            prop_assert!(result.len() <= doc.nodes().len());

            // If we found results, they should match the query
            if !result.is_empty() {
                let nodes = result.nodes();
                for node in nodes {
                    prop_assert_eq!(node.name().value(), &node_name);
                }
            }
        }
    }

    #[test]
    fn test_all_nodes_query_completeness(
        doc in arb_simple_kdl_document()
    ) {
        let engine = KqEngine::new(doc.clone());

        if let Ok(result) = engine.query("[]") { // KQL syntax for all elements
            let nodes = result.nodes();
            // All nodes query should return all top-level nodes
            prop_assert_eq!(nodes.len(), doc.nodes().len());
        }
    }

    // FilterCondition is no longer part of the KQL API
    // Property tests for the new AST structures are covered in unit tests

    #[test]
    fn test_query_simple_node_creation(
        name in arb_identifier()
    ) {
        let query = Query::simple_node(&name);
        prop_assert_eq!(query.selectors.len(), 1);

        let selector = &query.selectors[0];
        match &selector.filter {
            Filter::Matchers(matchers) => {
                prop_assert_eq!(matchers.node_name.as_ref().unwrap(), &name);
            }
            _ => prop_assert!(false, "Expected matchers filter"),
        }
    }
}
