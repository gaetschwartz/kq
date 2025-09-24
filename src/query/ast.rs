/// Query AST representation
#[derive(Debug, Clone, PartialEq)]
pub struct Query {
    pub selectors: Vec<Selector>,
}

/// Selector types for targeting different parts of KDL documents
#[derive(Debug, Clone, PartialEq)]
pub enum Selector {
    /// Select the root document: `.`
    Root,
    /// Select nodes by name: `.node`
    Node {
        name: String,
        children: Vec<Selector>,
    },
    /// Select all nodes: `.*`
    AllNodes { children: Vec<Selector> },
    /// Select node property: `.node.property`
    Property { name: String },
    /// Select node argument by index: `.node[0]`
    Argument { index: usize },
    /// Select node argument by name: `.node["name"]`
    NamedArgument { name: String },
    /// Recursive descent: `.node..child`
    Recursive { selector: Box<Selector> },
    /// Filter by condition: `.node[property="value"]`
    Filter {
        selector: Box<Selector>,
        condition: FilterCondition,
    },
}

/// Conditions for filtering nodes
#[derive(Debug, Clone, PartialEq)]
pub enum FilterCondition {
    /// Property equals value: `property="value"`
    PropertyEquals { property: String, value: String },
    /// Property exists: `property`
    PropertyExists { property: String },
    /// Argument equals value: `[0]="value"`
    ArgumentEquals { index: usize, value: String },
    /// Has child node: `has(child)`
    HasChild { name: String },
}

impl Query {
    pub fn new(selectors: Vec<Selector>) -> Self {
        Self { selectors }
    }

    pub fn simple_node(name: &str) -> Self {
        Self {
            selectors: vec![Selector::Node {
                name: name.to_string(),
                children: vec![],
            }],
        }
    }

    pub fn node_property(node: &str, property: &str) -> Self {
        Self {
            selectors: vec![Selector::Node {
                name: node.to_string(),
                children: vec![Selector::Property {
                    name: property.to_string(),
                }],
            }],
        }
    }

    pub fn root() -> Self {
        Self {
            selectors: vec![Selector::Root],
        }
    }
}

impl Selector {
    pub fn root() -> Self {
        Self::Root
    }

    pub fn node(name: &str) -> Self {
        Self::Node {
            name: name.to_string(),
            children: vec![],
        }
    }

    pub fn property(name: &str) -> Self {
        Self::Property {
            name: name.to_string(),
        }
    }

    pub fn argument(index: usize) -> Self {
        Self::Argument { index }
    }

    pub fn with_child(mut self, child: Selector) -> Self {
        match &mut self {
            Selector::Node { children, .. } => {
                children.push(child);
            }
            Selector::AllNodes { children } => {
                children.push(child);
            }
            _ => {
                // For non-container selectors, we can't add children
                // This might need to be handled differently based on requirements
            }
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_creation() {
        let query = Query::simple_node("test");
        assert_eq!(query.selectors.len(), 1);

        match &query.selectors[0] {
            Selector::Node { name, children } => {
                assert_eq!(name, "test");
                assert!(children.is_empty());
            }
            _ => panic!("Expected node selector"),
        }
    }

    #[test]
    fn test_node_property_query() {
        let query = Query::node_property("node", "prop");
        assert_eq!(query.selectors.len(), 1);

        match &query.selectors[0] {
            Selector::Node { name, children } => {
                assert_eq!(name, "node");
                assert_eq!(children.len(), 1);

                match &children[0] {
                    Selector::Property { name } => {
                        assert_eq!(name, "prop");
                    }
                    _ => panic!("Expected property selector"),
                }
            }
            _ => panic!("Expected node selector"),
        }
    }

    #[test]
    fn test_selector_with_child() {
        let selector = Selector::node("parent").with_child(Selector::property("child"));

        match selector {
            Selector::Node { name, children } => {
                assert_eq!(name, "parent");
                assert_eq!(children.len(), 1);

                match &children[0] {
                    Selector::Property { name } => {
                        assert_eq!(name, "child");
                    }
                    _ => panic!("Expected property selector"),
                }
            }
            _ => panic!("Expected node selector"),
        }
    }

    #[test]
    fn test_filter_condition_equality() {
        let condition1 = FilterCondition::PropertyEquals {
            property: "name".to_string(),
            value: "value".to_string(),
        };

        let condition2 = FilterCondition::PropertyEquals {
            property: "name".to_string(),
            value: "value".to_string(),
        };

        assert_eq!(condition1, condition2);
    }

    #[test]
    fn test_all_nodes_selector() {
        let selector = Selector::AllNodes { children: vec![] };
        match selector {
            Selector::AllNodes { children } => {
                assert!(children.is_empty());
            }
            _ => panic!("Expected all nodes selector"),
        }
    }

    #[test]
    fn test_argument_selector() {
        let selector = Selector::argument(2);
        match selector {
            Selector::Argument { index } => {
                assert_eq!(index, 2);
            }
            _ => panic!("Expected argument selector"),
        }
    }

    #[test]
    fn test_named_argument_selector() {
        let selector = Selector::NamedArgument {
            name: "arg".to_string(),
        };
        match selector {
            Selector::NamedArgument { name } => {
                assert_eq!(name, "arg");
            }
            _ => panic!("Expected named argument selector"),
        }
    }

    #[test]
    fn test_recursive_selector() {
        let child_selector = Selector::node("child");
        let recursive = Selector::Recursive {
            selector: Box::new(child_selector),
        };

        match recursive {
            Selector::Recursive { selector } => match selector.as_ref() {
                Selector::Node { name, .. } => {
                    assert_eq!(name, "child");
                }
                _ => panic!("Expected node selector in recursive"),
            },
            _ => panic!("Expected recursive selector"),
        }
    }

    #[test]
    fn test_filter_selector() {
        let node_selector = Selector::node("test");
        let condition = FilterCondition::PropertyExists {
            property: "enabled".to_string(),
        };
        let filter = Selector::Filter {
            selector: Box::new(node_selector),
            condition,
        };

        match filter {
            Selector::Filter {
                selector,
                condition,
            } => {
                match selector.as_ref() {
                    Selector::Node { name, .. } => {
                        assert_eq!(name, "test");
                    }
                    _ => panic!("Expected node selector in filter"),
                }
                match condition {
                    FilterCondition::PropertyExists { property } => {
                        assert_eq!(property, "enabled");
                    }
                    _ => panic!("Expected property exists condition"),
                }
            }
            _ => panic!("Expected filter selector"),
        }
    }

    #[test]
    fn test_filter_condition_variants() {
        // Test PropertyEquals
        let prop_eq = FilterCondition::PropertyEquals {
            property: "type".to_string(),
            value: "test".to_string(),
        };
        assert_eq!(
            prop_eq,
            FilterCondition::PropertyEquals {
                property: "type".to_string(),
                value: "test".to_string(),
            }
        );

        // Test PropertyExists
        let prop_exists = FilterCondition::PropertyExists {
            property: "enabled".to_string(),
        };
        assert_eq!(
            prop_exists,
            FilterCondition::PropertyExists {
                property: "enabled".to_string(),
            }
        );

        // Test ArgumentEquals
        let arg_eq = FilterCondition::ArgumentEquals {
            index: 0,
            value: "value".to_string(),
        };
        assert_eq!(
            arg_eq,
            FilterCondition::ArgumentEquals {
                index: 0,
                value: "value".to_string(),
            }
        );

        // Test HasChild
        let has_child = FilterCondition::HasChild {
            name: "child".to_string(),
        };
        assert_eq!(
            has_child,
            FilterCondition::HasChild {
                name: "child".to_string(),
            }
        );
    }

    #[test]
    fn test_selector_with_multiple_children() {
        let mut selector = Selector::node("parent");
        selector = selector.with_child(Selector::property("prop1"));
        selector = selector.with_child(Selector::property("prop2"));

        match selector {
            Selector::Node { name, children } => {
                assert_eq!(name, "parent");
                assert_eq!(children.len(), 2);

                match &children[0] {
                    Selector::Property { name } => assert_eq!(name, "prop1"),
                    _ => panic!("Expected property selector"),
                }

                match &children[1] {
                    Selector::Property { name } => assert_eq!(name, "prop2"),
                    _ => panic!("Expected property selector"),
                }
            }
            _ => panic!("Expected node selector"),
        }
    }

    #[test]
    fn test_all_nodes_with_children() {
        let all_nodes = Selector::AllNodes {
            children: vec![Selector::property("name")],
        };

        match all_nodes {
            Selector::AllNodes { children } => {
                assert_eq!(children.len(), 1);
                match &children[0] {
                    Selector::Property { name } => assert_eq!(name, "name"),
                    _ => panic!("Expected property selector"),
                }
            }
            _ => panic!("Expected all nodes selector"),
        }
    }

    #[test]
    fn test_query_with_multiple_selectors() {
        let selectors = vec![
            Selector::node("config"),
            Selector::property("database"),
            Selector::property("host"),
        ];
        let query = Query::new(selectors);

        assert_eq!(query.selectors.len(), 3);

        match &query.selectors[0] {
            Selector::Node { name, .. } => assert_eq!(name, "config"),
            _ => panic!("Expected node selector"),
        }

        match &query.selectors[1] {
            Selector::Property { name } => assert_eq!(name, "database"),
            _ => panic!("Expected property selector"),
        }

        match &query.selectors[2] {
            Selector::Property { name } => assert_eq!(name, "host"),
            _ => panic!("Expected property selector"),
        }
    }

    #[test]
    fn test_selector_clone() {
        let original = Selector::node("test");
        let cloned = original.clone();

        match (original, cloned) {
            (Selector::Node { name: name1, .. }, Selector::Node { name: name2, .. }) => {
                assert_eq!(name1, name2);
            }
            _ => panic!("Clone failed"),
        }
    }

    #[test]
    fn test_query_clone() {
        let original = Query::simple_node("test");
        let cloned = original.clone();

        assert_eq!(original.selectors.len(), cloned.selectors.len());
        match (&original.selectors[0], &cloned.selectors[0]) {
            (Selector::Node { name: name1, .. }, Selector::Node { name: name2, .. }) => {
                assert_eq!(name1, name2);
            }
            _ => panic!("Clone failed"),
        }
    }
}
