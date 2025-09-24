use crate::query::QueryResult;
use kdl::{KdlDocument, KdlNode, KdlValue};

/// Helper functions for common selector operations
pub struct SelectorOps;

impl SelectorOps {
    /// Find all nodes matching a given name in the document
    pub fn find_nodes_by_name(document: &KdlDocument, name: &str) -> Vec<KdlNode> {
        let mut results = Vec::new();

        for node in document.nodes() {
            if node.name().value() == name {
                results.push(node.clone());
            }
            // Search recursively in children
            Self::find_nodes_in_children(node, name, &mut results);
        }

        results
    }

    /// Find all nodes matching any name (wildcard)
    pub fn find_all_nodes(document: &KdlDocument) -> Vec<KdlNode> {
        let mut results = Vec::new();

        for node in document.nodes() {
            results.push(node.clone());
            Self::collect_all_children(node, &mut results);
        }

        results
    }

    /// Extract property values from nodes
    pub fn extract_properties(nodes: &[KdlNode], property_name: &str) -> Vec<KdlValue> {
        let mut values = Vec::new();

        for node in nodes {
            if let Some(value) = node.get(property_name) {
                values.push(value.clone());
            }
        }

        values
    }

    /// Extract argument values by index
    pub fn extract_arguments_by_index(nodes: &[KdlNode], index: usize) -> Vec<KdlValue> {
        let mut values = Vec::new();

        for node in nodes {
            if let Some(entry) = node.entries().get(index) {
                values.push(entry.value().clone());
            }
        }

        values
    }

    /// Extract named argument values
    pub fn extract_named_arguments(nodes: &[KdlNode], arg_name: &str) -> Vec<KdlValue> {
        let mut values = Vec::new();

        for node in nodes {
            for entry in node.entries() {
                if let Some(name) = entry.name() {
                    if name.value() == arg_name {
                        values.push(entry.value().clone());
                    }
                }
            }
        }

        values
    }

    /// Get node names as strings
    pub fn extract_node_names(nodes: &[KdlNode]) -> Vec<String> {
        nodes
            .iter()
            .map(|node| node.name().value().to_string())
            .collect()
    }

    /// Filter nodes by a predicate function
    pub fn filter_nodes<F>(nodes: &[KdlNode], predicate: F) -> Vec<KdlNode>
    where
        F: Fn(&KdlNode) -> bool,
    {
        nodes
            .iter()
            .filter(|node| predicate(node))
            .cloned()
            .collect()
    }

    /// Check if a node has a specific property
    pub fn has_property(node: &KdlNode, property_name: &str) -> bool {
        node.get(property_name).is_some()
    }

    /// Check if a node has a specific child
    pub fn has_child(node: &KdlNode, child_name: &str) -> bool {
        if let Some(children) = node.children() {
            children
                .nodes()
                .iter()
                .any(|child| child.name().value() == child_name)
        } else {
            false
        }
    }

    /// Get the string representation of a KDL value
    pub fn value_to_string(value: &KdlValue) -> String {
        match value {
            KdlValue::String(s) => s.clone(),
            KdlValue::Bool(b) => b.to_string(),
            KdlValue::Null => "null".to_string(),
            v => v.to_string(),
        }
    }

    /// Compare a KDL value with a string
    pub fn value_equals_string(value: &KdlValue, target: &str) -> bool {
        Self::value_to_string(value) == target
    }

    // Private helper methods

    fn find_nodes_in_children(node: &KdlNode, name: &str, results: &mut Vec<KdlNode>) {
        if let Some(children) = node.children() {
            for child in children.nodes() {
                if child.name().value() == name {
                    results.push(child.clone());
                }
                Self::find_nodes_in_children(child, name, results);
            }
        }
    }

    fn collect_all_children(node: &KdlNode, results: &mut Vec<KdlNode>) {
        if let Some(children) = node.children() {
            for child in children.nodes() {
                results.push(child.clone());
                Self::collect_all_children(child, results);
            }
        }
    }
}

/// Convert query results between different types
pub struct ResultConverter;

impl ResultConverter {
    /// Convert nodes to their names
    pub fn nodes_to_names(result: QueryResult) -> crate::error::Result<QueryResult> {
        let names = SelectorOps::extract_node_names(result.nodes());
        Ok(QueryResult::from_strings(names))
    }

    /// Convert values to strings
    pub fn values_to_strings(result: QueryResult) -> crate::error::Result<QueryResult> {
        let mut strings = Vec::new();
        for node in result.nodes() {
            if node.name().value().starts_with("value_") {
                if let Some(first_arg) = node.entries().first() {
                    strings.push(SelectorOps::value_to_string(first_arg.value()));
                }
            }
        }
        Ok(QueryResult::from_strings(strings))
    }

    /// Flatten nested results
    pub fn flatten(results: Vec<QueryResult>) -> QueryResult {
        let mut all_nodes = Vec::new();

        for result in results {
            all_nodes.extend(result.nodes().iter().cloned());
        }

        QueryResult::from_nodes(all_nodes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kdl::KdlDocument;

    #[test]
    fn test_find_nodes_by_name() {
        let kdl = r#"
            target "value1"
            other "value2"
            parent {
                target "nested"
                child "value3"
            }
            target "value4"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let nodes = SelectorOps::find_nodes_by_name(&kdl, "target");
        assert_eq!(nodes.len(), 3);

        for node in &nodes {
            assert_eq!(node.name().value(), "target");
        }
    }

    #[test]
    fn test_find_all_nodes() {
        let kdl = r#"
            node1 "value1"
            node2 {
                child1 "nested1"
                child2 "nested2"
            }
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let nodes = SelectorOps::find_all_nodes(&kdl);
        assert_eq!(nodes.len(), 4); // node1, node2, child1, child2
    }

    #[test]
    fn test_extract_properties() {
        let kdl = r#"
            node prop="value1" other="test1"
            node prop="value2"
            node other="test2"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let nodes: Vec<KdlNode> = kdl.nodes().to_vec();
        let values = SelectorOps::extract_properties(&nodes, "prop");

        assert_eq!(values.len(), 2);
        assert_eq!(SelectorOps::value_to_string(&values[0]), "value1");
        assert_eq!(SelectorOps::value_to_string(&values[1]), "value2");
    }

    #[test]
    fn test_extract_arguments_by_index() {
        let kdl = r#"
            node "arg0" "arg1" "arg2"
            node "other0" "other1"
            node "single"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let nodes: Vec<KdlNode> = kdl.nodes().to_vec();
        let values = SelectorOps::extract_arguments_by_index(&nodes, 1);

        assert_eq!(values.len(), 2); // First two nodes have arg at index 1
        assert_eq!(SelectorOps::value_to_string(&values[0]), "arg1");
        assert_eq!(SelectorOps::value_to_string(&values[1]), "other1");
    }

    #[test]
    fn test_extract_node_names() {
        let kdl = r#"
            first "value1"
            second "value2"
            third "value3"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let nodes: Vec<KdlNode> = kdl.nodes().to_vec();
        let names = SelectorOps::extract_node_names(&nodes);

        assert_eq!(names, vec!["first", "second", "third"]);
    }

    #[test]
    fn test_has_property() {
        let kdl = r#"
            node prop="value" other="test"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let node = &kdl.nodes()[0];
        assert!(SelectorOps::has_property(node, "prop"));
        assert!(SelectorOps::has_property(node, "other"));
        assert!(!SelectorOps::has_property(node, "missing"));
    }

    #[test]
    fn test_has_child() {
        let kdl = r#"
            parent {
                child1 "value1"
                child2 "value2"
            }
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let node = &kdl.nodes()[0];
        assert!(SelectorOps::has_child(node, "child1"));
        assert!(SelectorOps::has_child(node, "child2"));
        assert!(!SelectorOps::has_child(node, "missing"));
    }

    #[test]
    fn test_value_to_string() {
        assert_eq!(
            SelectorOps::value_to_string(&KdlValue::String("test".to_string())),
            "test"
        );
        assert_eq!(SelectorOps::value_to_string(&KdlValue::Bool(true)), "true");
        assert_eq!(SelectorOps::value_to_string(&KdlValue::Null), "null");
    }

    #[test]
    fn test_result_converter_nodes_to_names() {
        let kdl = r#"
            first "value1"
            second "value2"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let nodes: Vec<KdlNode> = kdl.nodes().to_vec();
        let result = QueryResult::from_nodes(nodes);
        let converted = ResultConverter::nodes_to_names(result).unwrap();

        // The converted result should have synthetic nodes with the node names
        let converted_nodes = converted.nodes();
        assert_eq!(converted_nodes.len(), 2);
        // Check the synthetic node entries contain the expected names
        assert_eq!(converted_nodes[0].entries()[0].value(), &KdlValue::String("first".to_string()));
        assert_eq!(converted_nodes[1].entries()[0].value(), &KdlValue::String("second".to_string()));
    }

    #[test]
    fn test_result_converter_flatten() {
        let results = vec![
            QueryResult::from_strings(vec!["a".to_string(), "b".to_string()]),
            QueryResult::from_strings(vec!["c".to_string()]),
            QueryResult::empty(),
        ];

        let flattened = ResultConverter::flatten(results);

        // The flattened result should have 3 synthetic nodes
        let nodes = flattened.nodes();
        assert_eq!(nodes.len(), 3);
        assert_eq!(nodes[0].entries()[0].value(), &KdlValue::String("a".to_string()));
        assert_eq!(nodes[1].entries()[0].value(), &KdlValue::String("b".to_string()));
        assert_eq!(nodes[2].entries()[0].value(), &KdlValue::String("c".to_string()));
    }
}
