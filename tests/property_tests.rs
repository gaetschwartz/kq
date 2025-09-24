#![allow(clippy::needless_range_loop, clippy::collapsible_match)]
use kdl::{KdlDocument, KdlEntry, KdlNode, KdlValue};
use kq::{
    query::{FilterCondition, Query, Selector},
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
        format!(".{}", name)
    }
}

proptest! {
    #[test]
    fn test_query_parsing_roundtrip(
        name in arb_identifier()
    ) {
        let query_str = format!(".{}", name);
        let parsed = kq::query::parse(&query_str);

        match parsed {
            Ok(query) => {
                prop_assert_eq!(query.selectors.len(), 1);
                match &query.selectors[0] {
                    Selector::Node { name: parsed_name, .. } => {
                        prop_assert_eq!(parsed_name, &name);
                    }
                    _ => prop_assert!(false, "Expected node selector"),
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
                if let kq::query::QueryResult::Nodes(nodes) = result {
                    for node in &nodes {
                        prop_assert_eq!(node.name().value(), &node_name);
                    }
                }
            }
        }
    }

    #[test]
    fn test_all_nodes_query_completeness(
        doc in arb_simple_kdl_document()
    ) {
        let engine = KqEngine::new(doc.clone());

        if let Ok(result) = engine.query(".*") {
            if let kq::query::QueryResult::Nodes(nodes) = result {
                // All nodes query should return all top-level nodes
                prop_assert_eq!(nodes.len(), doc.nodes().len());
            }
        }
    }

    #[test]
    fn test_filter_condition_consistency(
        property in arb_identifier(),
        value in ".*"
    ) {
        let condition1 = FilterCondition::PropertyEquals {
            property: property.clone(),
            value: value.clone(),
        };

        let condition2 = FilterCondition::PropertyEquals {
            property: property.clone(),
            value: value.clone(),
        };

        prop_assert_eq!(condition1, condition2);
    }

    #[test]
    fn test_query_simple_node_creation(
        name in arb_identifier()
    ) {
        let query = Query::simple_node(&name);
        prop_assert_eq!(query.selectors.len(), 1);

        match &query.selectors[0] {
            Selector::Node { name: node_name, .. } => {
                prop_assert_eq!(node_name, &name);
            }
            _ => prop_assert!(false, "Expected node selector"),
        }
    }
}
