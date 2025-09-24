use crate::error::Result;
use crate::query::{Accessor, MatcherOperator, MatcherValue};
use kdl::{KdlNode, KdlValue};

impl super::QueryExecutor<'_> {
    /// Check if an accessor exists/is valid for a node
    pub(super) fn accessor_exists(&self, node: &KdlNode, accessor: &Accessor) -> Result<bool> {
        match accessor {
            Accessor::Val(index) => {
                let idx = index.unwrap_or(0) as usize;
                Ok(node.entries().get(idx).is_some())
            }
            Accessor::Prop(name) => Ok(node.get(name.as_str()).is_some()),
            Accessor::Property(name) => Ok(node.get(name.as_str()).is_some()),
            Accessor::Name => Ok(true), // Every node has a name
            Accessor::Tag => Ok(node.ty().is_some()),
            Accessor::Values => Ok(!node.entries().is_empty()),
            Accessor::Props => {
                // Check if node has any named properties
                Ok(node.entries().iter().any(|entry| entry.name().is_some()))
            }
        }
    }

    /// Get the value from a node using an accessor
    pub(super) fn get_accessor_value(
        &self,
        node: &KdlNode,
        accessor: &Accessor,
    ) -> Result<Option<KdlValue>> {
        match accessor {
            Accessor::Val(index) => {
                let idx = index.unwrap_or(0) as usize;
                Ok(node.entries().get(idx).map(|entry| entry.value().clone()))
            }
            Accessor::Prop(name) | Accessor::Property(name) => {
                Ok(node.get(name.as_str()).cloned())
            }
            Accessor::Name => {
                Ok(Some(KdlValue::String(node.name().value().to_string())))
            }
            Accessor::Tag => {
                if let Some(tag) = node.ty() {
                    Ok(Some(KdlValue::String(tag.value().to_string())))
                } else {
                    Ok(None)
                }
            }
            Accessor::Values => {
                // Return the first value, similar to val()
                Ok(node.entries().first().map(|entry| entry.value().clone()))
            }
            Accessor::Props => {
                // Return the first property value
                for entry in node.entries() {
                    if entry.name().is_some() {
                        return Ok(Some(entry.value().clone()));
                    }
                }
                Ok(None)
            }
        }
    }

    /// Compare a node value with an expected value using an operator
    pub(super) fn compare_values(
        &self,
        node_value: &KdlValue,
        operator: &MatcherOperator,
        expected_value: &MatcherValue,
    ) -> Result<bool> {
        match operator {
            MatcherOperator::Equal => Ok(self.values_equal(node_value, expected_value)),
            MatcherOperator::NotEqual => Ok(!self.values_equal(node_value, expected_value)),
            MatcherOperator::GreaterThan => self.compare_numeric(node_value, expected_value, |a, b| a > b),
            MatcherOperator::LessThan => self.compare_numeric(node_value, expected_value, |a, b| a < b),
            MatcherOperator::GreaterThanOrEqual => self.compare_numeric(node_value, expected_value, |a, b| a >= b),
            MatcherOperator::LessThanOrEqual => self.compare_numeric(node_value, expected_value, |a, b| a <= b),
            MatcherOperator::StartsWith => self.compare_string(node_value, expected_value, |s, pattern| s.starts_with(pattern)),
            MatcherOperator::EndsWith => self.compare_string(node_value, expected_value, |s, pattern| s.ends_with(pattern)),
            MatcherOperator::Contains => self.compare_string(node_value, expected_value, |s, pattern| s.contains(pattern)),
        }
    }

    /// Check if two values are equal
    fn values_equal(&self, node_value: &KdlValue, expected_value: &MatcherValue) -> bool {
        match (node_value, expected_value) {
            (KdlValue::String(s1), MatcherValue::String(s2)) => s1 == s2,
            (KdlValue::Integer(n), MatcherValue::Number(f)) => *n as f64 == *f,
            (KdlValue::Float(f1), MatcherValue::Number(f2)) => *f1 == *f2,
            (KdlValue::Bool(b), MatcherValue::Keyword(k)) => {
                match k.as_str() {
                    "true" => *b,
                    "false" => !*b,
                    _ => false,
                }
            }
            (KdlValue::Null, MatcherValue::Keyword(k)) => k == "null",
            // Type annotation comparison
            (_, MatcherValue::Type(_expected_type)) => {
                // This would need access to the node's type, which we don't have here
                // For now, return false - this should be handled at a higher level
                false
            }
            _ => false,
        }
    }

    /// Compare numeric values
    fn compare_numeric<F>(&self, node_value: &KdlValue, expected_value: &MatcherValue, op: F) -> Result<bool>
    where
        F: Fn(f64, f64) -> bool,
    {
        let node_num = match node_value {
            KdlValue::Integer(n) => *n as f64,
            KdlValue::Float(f) => *f,
            _ => return Ok(false), // Not a number, comparison fails
        };

        if let MatcherValue::Number(expected_num) = expected_value {
            Ok(op(node_num, *expected_num))
        } else {
            Ok(false)
        }
    }

    /// Compare string values
    fn compare_string<F>(&self, node_value: &KdlValue, expected_value: &MatcherValue, op: F) -> Result<bool>
    where
        F: Fn(&str, &str) -> bool,
    {
        if let KdlValue::String(node_str) = node_value {
            if let MatcherValue::String(expected_str) = expected_value {
                Ok(op(node_str, expected_str))
            } else {
                Ok(false)
            }
        } else {
            Ok(false) // Not a string, comparison fails
        }
    }

    /// Collect all descendants of a node recursively
    pub(super) fn collect_all_descendants(&self, node: &KdlNode, result: &mut Vec<KdlNode>) {
        if let Some(children) = node.children() {
            for child in children.nodes() {
                result.push(child.clone());
                // Recursively collect descendants
                self.collect_all_descendants(child, result);
            }
        }
    }

    /// Find the immediate next sibling of a node
    pub(super) fn find_immediate_sibling(&self, _node: &KdlNode) -> Option<KdlNode> {
        // Finding siblings requires knowledge of the parent context
        // This is complex with the current KDL API - for now return None
        // A full implementation would need to track node positions
        None
    }

    /// Find all following siblings of a node
    pub(super) fn find_following_siblings(&self, _node: &KdlNode) -> Vec<KdlNode> {
        // Finding siblings requires knowledge of the parent context
        // This is complex with the current KDL API - for now return empty vec
        // A full implementation would need to track node positions
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operations::QueryExecutor;
    use kdl::KdlDocument;

    #[test]
    fn test_accessor_exists_val() {
        let kdl = r#"
            node "value1" "value2"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let executor = QueryExecutor::new(&kdl);
        let node = &kdl.nodes()[0];

        assert!(executor.accessor_exists(node, &Accessor::val()).unwrap());
        assert!(executor.accessor_exists(node, &Accessor::val_index(1)).unwrap());
        assert!(!executor.accessor_exists(node, &Accessor::val_index(5)).unwrap());
    }

    #[test]
    fn test_accessor_exists_prop() {
        let kdl = r#"
            node prop="value" other="test"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let executor = QueryExecutor::new(&kdl);
        let node = &kdl.nodes()[0];

        assert!(executor.accessor_exists(node, &Accessor::prop("prop")).unwrap());
        assert!(!executor.accessor_exists(node, &Accessor::prop("missing")).unwrap());
    }

    #[test]
    fn test_get_accessor_value_name() {
        let kdl = r#"
            my_node "value"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let executor = QueryExecutor::new(&kdl);
        let node = &kdl.nodes()[0];

        let value = executor.get_accessor_value(node, &Accessor::Name).unwrap();
        assert_eq!(value, Some(KdlValue::String("my_node".to_string())));
    }

    #[test]
    fn test_compare_values_equal() {
        let doc = KdlDocument::new();
        let executor = QueryExecutor::new(&doc);

        let node_value = KdlValue::String("test".to_string());
        let expected_value = MatcherValue::String("test".to_string());

        assert!(executor.compare_values(&node_value, &MatcherOperator::Equal, &expected_value).unwrap());

        let different_value = MatcherValue::String("different".to_string());
        assert!(!executor.compare_values(&node_value, &MatcherOperator::Equal, &different_value).unwrap());
    }

    #[test]
    fn test_compare_values_numeric() {
        let doc = KdlDocument::new();
        let executor = QueryExecutor::new(&doc);

        let node_value = KdlValue::Integer(42);
        let expected_value = MatcherValue::Number(40.0);

        assert!(executor.compare_values(&node_value, &MatcherOperator::GreaterThan, &expected_value).unwrap());
        assert!(!executor.compare_values(&node_value, &MatcherOperator::LessThan, &expected_value).unwrap());
    }

    #[test]
    fn test_compare_values_string_ops() {
        let doc = KdlDocument::new();
        let executor = QueryExecutor::new(&doc);

        let node_value = KdlValue::String("hello world".to_string());
        let pattern = MatcherValue::String("hello".to_string());

        assert!(executor.compare_values(&node_value, &MatcherOperator::StartsWith, &pattern).unwrap());
        assert!(executor.compare_values(&node_value, &MatcherOperator::Contains, &pattern).unwrap());
        assert!(!executor.compare_values(&node_value, &MatcherOperator::EndsWith, &pattern).unwrap());
    }
}