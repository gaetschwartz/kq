use crate::error::Result;
use crate::query::{FilterCondition, QueryResult, Selector};
use kdl::{KdlNode, KdlValue};

impl super::QueryExecutor<'_> {
    pub(super) fn select_nodes_by_name(
        &self,
        input: &QueryResult,
        name: &str,
    ) -> Result<Vec<KdlNode>> {
        match input {
            QueryResult::Nodes(nodes) => {
                let mut result = Vec::new();
                for node in nodes {
                    if node.name().value() == name {
                        result.push(node.clone());
                    }
                    // Also search in children
                    result.extend(self.search_children_by_name(node, name));
                }
                Ok(result)
            }
            _ => Ok(Vec::new()),
        }
    }

    pub(super) fn select_all_nodes(&self, input: &QueryResult) -> Result<Vec<KdlNode>> {
        match input {
            QueryResult::Nodes(nodes) => Ok(nodes.clone()),
            _ => Ok(Vec::new()),
        }
    }

    pub(super) fn select_properties(&self, input: &QueryResult, name: &str) -> Result<QueryResult> {
        match input {
            QueryResult::Nodes(nodes) => {
                let mut values = Vec::new();
                for node in nodes {
                    // First check for attributes/properties on the node
                    if let Some(value) = node.get(name) {
                        values.push(value.clone());
                    } else if let Some(children) = node.children() {
                        // Then check for child nodes with the given name and extract their first argument
                        for child in children.nodes() {
                            if child.name().value() == name {
                                if let Some(first_arg) = child.entries().first() {
                                    values.push(first_arg.value().clone());
                                }
                            }
                        }
                    }
                }
                Ok(QueryResult::Values(values))
            }
            _ => Ok(QueryResult::Empty),
        }
    }

    pub(super) fn select_arguments_by_index(
        &self,
        input: &QueryResult,
        index: usize,
    ) -> Result<QueryResult> {
        match input {
            QueryResult::Nodes(nodes) => {
                let mut values = Vec::new();
                for node in nodes {
                    if let Some(entry) = node.entries().get(index) {
                        values.push(entry.value().clone());
                    }
                }
                Ok(QueryResult::Values(values))
            }
            _ => Ok(QueryResult::Empty),
        }
    }

    pub(super) fn select_named_arguments(
        &self,
        input: &QueryResult,
        name: &str,
    ) -> Result<QueryResult> {
        match input {
            QueryResult::Nodes(nodes) => {
                let mut values = Vec::new();
                for node in nodes {
                    for entry in node.entries() {
                        if let Some(entry_name) = entry.name() {
                            if entry_name.value() == name {
                                values.push(entry.value().clone());
                            }
                        }
                    }
                }
                Ok(QueryResult::Values(values))
            }
            _ => Ok(QueryResult::Empty),
        }
    }

    pub(super) fn execute_filter(
        &self,
        input: &QueryResult,
        selector: &Selector,
        condition: &FilterCondition,
    ) -> Result<QueryResult> {
        // First apply the selector to get candidate nodes
        let candidates = self.execute_selector(selector, input)?;

        // Then filter based on the condition
        match candidates {
            QueryResult::Nodes(nodes) => {
                let filtered = nodes
                    .into_iter()
                    .filter(|node| self.matches_condition(node, condition))
                    .collect();
                Ok(QueryResult::Nodes(filtered))
            }
            other => Ok(other), // Pass through non-node results
        }
    }

    pub(super) fn execute_recursive(
        &self,
        input: &QueryResult,
        selector: &Selector,
    ) -> Result<QueryResult> {
        match input {
            QueryResult::Nodes(nodes) => {
                let mut all_results = Vec::new();

                for node in nodes {
                    // Check if current node matches selector directly (without recursion)
                    match selector {
                        Selector::Node { name, children: _ } => {
                            if node.name().value() == name {
                                all_results.push(node.clone());
                            }
                        }
                        // For other selector types, use the regular execute_selector
                        _ => {
                            let node_result = self.execute_selector(
                                selector,
                                &QueryResult::Nodes(vec![node.clone()]),
                            )?;
                            if let QueryResult::Nodes(mut found) = node_result {
                                all_results.append(&mut found);
                            }
                        }
                    }

                    // Recursively search children
                    if let Some(children) = node.children() {
                        let child_nodes: Vec<KdlNode> = children.nodes().to_vec();
                        let recursive_result =
                            self.execute_recursive(&QueryResult::Nodes(child_nodes), selector)?;
                        if let QueryResult::Nodes(mut found) = recursive_result {
                            all_results.append(&mut found);
                        }
                    }
                }

                Ok(QueryResult::Nodes(all_results))
            }
            _ => Ok(QueryResult::Empty),
        }
    }

    #[allow(clippy::only_used_in_recursion)]
    fn search_children_by_name(&self, node: &KdlNode, name: &str) -> Vec<KdlNode> {
        let mut result = Vec::new();

        if let Some(children) = node.children() {
            for child in children.nodes() {
                if child.name().value() == name {
                    result.push(child.clone());
                }
                // Recursively search in child's children
                result.extend(self.search_children_by_name(child, name));
            }
        }

        result
    }

    fn matches_condition(&self, node: &KdlNode, condition: &FilterCondition) -> bool {
        match condition {
            FilterCondition::PropertyEquals { property, value } => {
                if let Some(prop_value) = node.get(property.as_str()) {
                    self.value_to_string(prop_value) == *value
                } else {
                    false
                }
            }
            FilterCondition::PropertyExists { property } => node.get(property.as_str()).is_some(),
            FilterCondition::ArgumentEquals { index, value } => {
                if let Some(entry) = node.entries().get(*index) {
                    self.value_to_string(entry.value()) == *value
                } else {
                    false
                }
            }
            FilterCondition::HasChild { name } => {
                if let Some(children) = node.children() {
                    children
                        .nodes()
                        .iter()
                        .any(|child| child.name().value() == name)
                } else {
                    false
                }
            }
        }
    }

    fn value_to_string(&self, value: &KdlValue) -> String {
        match value {
            KdlValue::String(s) => s.clone(),
            KdlValue::Bool(b) => b.to_string(),
            KdlValue::Null => "null".to_string(),
            v => v.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operations::QueryExecutor;
    use crate::query::{FilterCondition, Selector};
    use kdl::KdlDocument;

    #[test]
    fn test_select_nodes_by_name() {
        let kdl = r#"
            target "value1"
            other "value2"
            target "value3"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let executor = QueryExecutor::new(&kdl);
        let input = QueryResult::Nodes(kdl.nodes().to_vec());
        let result = executor.select_nodes_by_name(&input, "target").unwrap();

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].name().value(), "target");
        assert_eq!(result[1].name().value(), "target");
    }

    #[test]
    fn test_select_properties() {
        let kdl = r#"
            node prop="value1" other="value2"
            node prop="value3"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let executor = QueryExecutor::new(&kdl);
        let input = QueryResult::Nodes(kdl.nodes().to_vec());
        let result = executor.select_properties(&input, "prop").unwrap();

        match result {
            QueryResult::Values(values) => {
                assert_eq!(values.len(), 2);
            }
            _ => panic!("Expected values result"),
        }
    }

    #[test]
    fn test_select_arguments_by_index() {
        let kdl = r#"
            node "arg0" "arg1" "arg2"
            node "other0"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let executor = QueryExecutor::new(&kdl);
        let input = QueryResult::Nodes(kdl.nodes().to_vec());
        let result = executor.select_arguments_by_index(&input, 1).unwrap();

        match result {
            QueryResult::Values(values) => {
                assert_eq!(values.len(), 1); // Only first node has arg at index 1
                assert_eq!(executor.value_to_string(&values[0]), "arg1");
            }
            _ => panic!("Expected values result"),
        }
    }

    #[test]
    fn test_filter_property_equals() {
        let kdl = r#"
            node type="good" value=1
            node type="bad" value=2
            node type="good" value=3
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let executor = QueryExecutor::new(&kdl);
        let condition = FilterCondition::PropertyEquals {
            property: "type".to_string(),
            value: "good".to_string(),
        };

        let input = QueryResult::Nodes(kdl.nodes().to_vec());
        let selector = Selector::node("node");
        let result = executor
            .execute_filter(&input, &selector, &condition)
            .unwrap();

        match result {
            QueryResult::Nodes(nodes) => {
                assert_eq!(nodes.len(), 2);
                for node in &nodes {
                    assert_eq!(executor.value_to_string(node.get("type").unwrap()), "good");
                }
            }
            _ => panic!("Expected nodes result"),
        }
    }

    #[test]
    fn test_filter_property_exists() {
        let kdl = r#"
            node prop="value"
            node other="value"
            node prop="another"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let executor = QueryExecutor::new(&kdl);
        let condition = FilterCondition::PropertyExists {
            property: "prop".to_string(),
        };

        let input = QueryResult::Nodes(kdl.nodes().to_vec());
        let selector = Selector::node("node");
        let result = executor
            .execute_filter(&input, &selector, &condition)
            .unwrap();

        match result {
            QueryResult::Nodes(nodes) => {
                assert_eq!(nodes.len(), 2);
                for node in &nodes {
                    assert!(node.get("prop").is_some());
                }
            }
            _ => panic!("Expected nodes result"),
        }
    }

    #[test]
    fn test_recursive_search() {
        let kdl = r#"
            parent {
                target "child1"
                other {
                    target "nested"
                }
            }
            target "root"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let executor = QueryExecutor::new(&kdl);
        let input = QueryResult::Nodes(kdl.nodes().to_vec());
        let selector = Selector::node("target");
        let result = executor.execute_recursive(&input, &selector).unwrap();

        match result {
            QueryResult::Nodes(nodes) => {
                assert_eq!(nodes.len(), 3); // root, child1, and nested
                for node in &nodes {
                    assert_eq!(node.name().value(), "target");
                }
            }
            _ => panic!("Expected nodes result"),
        }
    }
}
