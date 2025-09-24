/// KQL Query AST representation
#[derive(Debug, Clone, PartialEq)]
pub struct Query {
    /// Top-level query consisting of selectors combined with `||`
    pub selectors: Vec<Selector>,
}

/// A selector consists of filters connected by selector operators
#[derive(Debug, Clone, PartialEq)]
pub struct Selector {
    /// The initial filter (can be top() or matchers)
    pub filter: Filter,
    /// Chain of subsequent filters connected by operators
    pub chain: Vec<(SelectorOperator, Filter)>,
}

/// Selector operators for connecting filters
#[derive(Debug, Clone, PartialEq)]
pub enum SelectorOperator {
    /// Direct child: `>`
    Child,
    /// Descendant: `>>`
    Descendant,
    /// Immediate sibling: `+`
    ImmediateSibling,
    /// Following sibling: `++`
    FollowingSibling,
}

/// A filter can be top() or a set of matchers
#[derive(Debug, Clone, PartialEq)]
pub enum Filter {
    /// Top-level document children: `top()`
    Top,
    /// Collection of matchers for filtering nodes
    Matchers(Matchers),
}

/// Matchers define what nodes to select
#[derive(Debug, Clone, PartialEq)]
pub struct Matchers {
    /// Optional type matcher: `(foo)` or `()`
    pub type_matcher: Option<TypeMatcher>,
    /// Optional node name (string)
    pub node_name: Option<String>,
    /// Zero or more accessor matchers: `[...]`
    pub accessor_matchers: Vec<AccessorMatcher>,
}

/// Type matchers for node type annotations
#[derive(Debug, Clone, PartialEq)]
pub enum TypeMatcher {
    /// Any type annotation: `()`
    Any,
    /// Specific type: `(foo)`
    Specific(String),
}

/// Accessor matchers using `[...]` syntax
#[derive(Debug, Clone, PartialEq)]
pub enum AccessorMatcher {
    /// Simple accessor without comparison: `[val()]`, `[prop()]`, etc.
    Simple(Accessor),
    /// Accessor with comparison: `[val() = 1]`, `[prop(name) > 5]`, etc.
    Comparison {
        accessor: Accessor,
        operator: MatcherOperator,
        value: MatcherValue,
    },
}

/// Accessors for getting node data
#[derive(Debug, Clone, PartialEq)]
pub enum Accessor {
    /// Node value by index: `val()` (index 0) or `val(1)` (index 1)
    Val(Option<i64>),
    /// Node property by name: `prop(foo)`
    Prop(String),
    /// Node name: `name()`
    Name,
    /// Node tag: `tag()`
    Tag,
    /// All values: `values()` (not in spec but mentioned)
    Values,
    /// All properties: `props()` (not in spec but mentioned)
    Props,
    /// Shorthand property: `foo` is equivalent to `prop(foo)`
    Property(String),
}

/// Operators for comparisons in accessor matchers
#[derive(Debug, Clone, PartialEq)]
pub enum MatcherOperator {
    /// Equal: `=`
    Equal,
    /// Not equal: `!=`
    NotEqual,
    /// Greater than: `>`
    GreaterThan,
    /// Less than: `<`
    LessThan,
    /// Greater than or equal: `>=`
    GreaterThanOrEqual,
    /// Less than or equal: `<=`
    LessThanOrEqual,
    /// Starts with (strings only): `^=`
    StartsWith,
    /// Ends with (strings only): `$=`
    EndsWith,
    /// Contains (strings only): `*=`
    Contains,
}

/// Values used in comparisons
#[derive(Debug, Clone, PartialEq)]
pub enum MatcherValue {
    /// String value
    String(String),
    /// Number value (integer or float)
    Number(f64),
    /// Keyword value (true, false, null)
    Keyword(String),
    /// Type annotation value: `(foo)`
    Type(String),
}

impl Query {
    /// Create a new query from selectors
    pub fn new(selectors: Vec<Selector>) -> Self {
        Self { selectors }
    }

    /// Create a simple query selecting nodes by name
    pub fn simple_node(name: &str) -> Self {
        Self {
            selectors: vec![Selector::simple_node(name)],
        }
    }

    /// Create a query for top-level children
    pub fn top() -> Self {
        Self {
            selectors: vec![Selector::top()],
        }
    }

    /// Create a query selecting all elements
    pub fn all() -> Self {
        Self {
            selectors: vec![Selector::all()],
        }
    }
}

impl Selector {
    /// Create a selector for top-level children
    pub fn top() -> Self {
        Self {
            filter: Filter::Top,
            chain: Vec::new(),
        }
    }

    /// Create a simple node selector
    pub fn simple_node(name: &str) -> Self {
        Self {
            filter: Filter::Matchers(Matchers {
                type_matcher: None,
                node_name: Some(name.to_string()),
                accessor_matchers: Vec::new(),
            }),
            chain: Vec::new(),
        }
    }

    /// Create a selector that matches all elements
    pub fn all() -> Self {
        Self {
            filter: Filter::Matchers(Matchers {
                type_matcher: None,
                node_name: None,
                accessor_matchers: Vec::new(),
            }),
            chain: Vec::new(),
        }
    }

    /// Add a child selector with the given operator
    pub fn with_operator(mut self, operator: SelectorOperator, filter: Filter) -> Self {
        self.chain.push((operator, filter));
        self
    }

    /// Add a direct child filter
    pub fn child(self, filter: Filter) -> Self {
        self.with_operator(SelectorOperator::Child, filter)
    }

    /// Add a descendant filter
    pub fn descendant(self, filter: Filter) -> Self {
        self.with_operator(SelectorOperator::Descendant, filter)
    }
}

impl Filter {
    /// Create a filter from matchers
    pub fn from_matchers(matchers: Matchers) -> Self {
        Self::Matchers(matchers)
    }

    /// Create a simple node name filter
    pub fn node(name: &str) -> Self {
        Self::Matchers(Matchers {
            type_matcher: None,
            node_name: Some(name.to_string()),
            accessor_matchers: Vec::new(),
        })
    }

    /// Create a filter that matches all elements
    pub fn all() -> Self {
        Self::Matchers(Matchers {
            type_matcher: None,
            node_name: None,
            accessor_matchers: Vec::new(),
        })
    }
}

impl Matchers {
    /// Create empty matchers
    pub fn new() -> Self {
        Self {
            type_matcher: None,
            node_name: None,
            accessor_matchers: Vec::new(),
        }
    }

    /// Set the node name
    pub fn with_node_name(mut self, name: String) -> Self {
        self.node_name = Some(name);
        self
    }

    /// Set the type matcher
    pub fn with_type_matcher(mut self, type_matcher: TypeMatcher) -> Self {
        self.type_matcher = Some(type_matcher);
        self
    }

    /// Add an accessor matcher
    pub fn with_accessor_matcher(mut self, matcher: AccessorMatcher) -> Self {
        self.accessor_matchers.push(matcher);
        self
    }
}

impl Default for Matchers {
    fn default() -> Self {
        Self::new()
    }
}

impl AccessorMatcher {
    /// Create a simple accessor matcher
    pub fn simple(accessor: Accessor) -> Self {
        Self::Simple(accessor)
    }

    /// Create a comparison accessor matcher
    pub fn comparison(accessor: Accessor, operator: MatcherOperator, value: MatcherValue) -> Self {
        Self::Comparison {
            accessor,
            operator,
            value,
        }
    }
}

impl Accessor {
    /// Create a val() accessor (first value, index 0)
    pub fn val() -> Self {
        Self::Val(None)
    }

    /// Create a val(index) accessor
    pub fn val_index(index: i64) -> Self {
        Self::Val(Some(index))
    }

    /// Create a prop(name) accessor
    pub fn prop(name: &str) -> Self {
        Self::Prop(name.to_string())
    }

    /// Create a property shorthand accessor
    pub fn property(name: &str) -> Self {
        Self::Property(name.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_creation() {
        let query = Query::simple_node("test");
        assert_eq!(query.selectors.len(), 1);

        let selector = &query.selectors[0];
        match &selector.filter {
            Filter::Matchers(matchers) => {
                assert_eq!(matchers.node_name.as_ref().unwrap(), "test");
                assert!(matchers.type_matcher.is_none());
                assert!(matchers.accessor_matchers.is_empty());
            }
            _ => panic!("Expected matchers filter"),
        }
        assert!(selector.chain.is_empty());
    }

    #[test]
    fn test_top_query() {
        let query = Query::top();
        assert_eq!(query.selectors.len(), 1);

        let selector = &query.selectors[0];
        match &selector.filter {
            Filter::Top => {}
            _ => panic!("Expected top filter"),
        }
        assert!(selector.chain.is_empty());
    }

    #[test]
    fn test_all_query() {
        let query = Query::all();
        assert_eq!(query.selectors.len(), 1);

        let selector = &query.selectors[0];
        match &selector.filter {
            Filter::Matchers(matchers) => {
                assert!(matchers.node_name.is_none());
                assert!(matchers.type_matcher.is_none());
                assert!(matchers.accessor_matchers.is_empty());
            }
            _ => panic!("Expected matchers filter"),
        }
    }

    #[test]
    fn test_selector_with_chain() {
        let selector = Selector::simple_node("parent")
            .child(Filter::node("child"));

        match &selector.filter {
            Filter::Matchers(matchers) => {
                assert_eq!(matchers.node_name.as_ref().unwrap(), "parent");
            }
            _ => panic!("Expected matchers filter"),
        }

        assert_eq!(selector.chain.len(), 1);
        let (op, filter) = &selector.chain[0];
        assert_eq!(op, &SelectorOperator::Child);
        match filter {
            Filter::Matchers(matchers) => {
                assert_eq!(matchers.node_name.as_ref().unwrap(), "child");
            }
            _ => panic!("Expected matchers filter"),
        }
    }

    #[test]
    fn test_accessor_matcher_simple() {
        let matcher = AccessorMatcher::simple(Accessor::val());
        match matcher {
            AccessorMatcher::Simple(Accessor::Val(None)) => {}
            _ => panic!("Expected simple val() accessor"),
        }
    }

    #[test]
    fn test_accessor_matcher_comparison() {
        let matcher = AccessorMatcher::comparison(
            Accessor::prop("name"),
            MatcherOperator::Equal,
            MatcherValue::String("test".to_string()),
        );

        match matcher {
            AccessorMatcher::Comparison {
                accessor,
                operator,
                value,
            } => {
                match accessor {
                    Accessor::Prop(name) => assert_eq!(name, "name"),
                    _ => panic!("Expected prop accessor"),
                }
                assert_eq!(operator, MatcherOperator::Equal);
                match value {
                    MatcherValue::String(s) => assert_eq!(s, "test"),
                    _ => panic!("Expected string value"),
                }
            }
            _ => panic!("Expected comparison matcher"),
        }
    }

    #[test]
    fn test_type_matcher() {
        let matchers = Matchers::new()
            .with_type_matcher(TypeMatcher::Specific("foo".to_string()));

        assert_eq!(matchers.type_matcher.unwrap(), TypeMatcher::Specific("foo".to_string()));
    }

    #[test]
    fn test_matcher_operators() {
        assert_eq!(MatcherOperator::Equal, MatcherOperator::Equal);
        assert_ne!(MatcherOperator::Equal, MatcherOperator::NotEqual);
        assert_eq!(MatcherOperator::StartsWith, MatcherOperator::StartsWith);
    }

    #[test]
    fn test_matcher_values() {
        let string_val = MatcherValue::String("hello".to_string());
        let number_val = MatcherValue::Number(42.0);
        let keyword_val = MatcherValue::Keyword("true".to_string());
        let type_val = MatcherValue::Type("foo".to_string());

        match string_val {
            MatcherValue::String(s) => assert_eq!(s, "hello"),
            _ => panic!("Expected string value"),
        }

        match number_val {
            MatcherValue::Number(n) => assert_eq!(n, 42.0),
            _ => panic!("Expected number value"),
        }

        match keyword_val {
            MatcherValue::Keyword(k) => assert_eq!(k, "true"),
            _ => panic!("Expected keyword value"),
        }

        match type_val {
            MatcherValue::Type(t) => assert_eq!(t, "foo"),
            _ => panic!("Expected type value"),
        }
    }

    #[test]
    fn test_accessor_variants() {
        let val_default = Accessor::val();
        let val_indexed = Accessor::val_index(2);
        let prop_accessor = Accessor::prop("name");
        let property_accessor = Accessor::property("name");
        let name_accessor = Accessor::Name;
        let tag_accessor = Accessor::Tag;

        match val_default {
            Accessor::Val(None) => {}
            _ => panic!("Expected val() accessor"),
        }

        match val_indexed {
            Accessor::Val(Some(2)) => {}
            _ => panic!("Expected val(2) accessor"),
        }

        match prop_accessor {
            Accessor::Prop(name) => assert_eq!(name, "name"),
            _ => panic!("Expected prop(name) accessor"),
        }

        match property_accessor {
            Accessor::Property(name) => assert_eq!(name, "name"),
            _ => panic!("Expected property shorthand accessor"),
        }

        assert_eq!(name_accessor, Accessor::Name);
        assert_eq!(tag_accessor, Accessor::Tag);
    }

    #[test]
    fn test_selector_operators() {
        assert_eq!(SelectorOperator::Child, SelectorOperator::Child);
        assert_ne!(SelectorOperator::Child, SelectorOperator::Descendant);
        assert_eq!(SelectorOperator::ImmediateSibling, SelectorOperator::ImmediateSibling);
        assert_eq!(SelectorOperator::FollowingSibling, SelectorOperator::FollowingSibling);
    }

    #[test]
    fn test_complex_selector() {
        let selector = Selector::simple_node("package")
            .descendant(Filter::node("dependencies"))
            .child(Filter::all());

        // Should have a "package" filter with two chained operations
        match &selector.filter {
            Filter::Matchers(matchers) => {
                assert_eq!(matchers.node_name.as_ref().unwrap(), "package");
            }
            _ => panic!("Expected matchers filter"),
        }

        assert_eq!(selector.chain.len(), 2);

        let (op1, filter1) = &selector.chain[0];
        assert_eq!(op1, &SelectorOperator::Descendant);
        match filter1 {
            Filter::Matchers(matchers) => {
                assert_eq!(matchers.node_name.as_ref().unwrap(), "dependencies");
            }
            _ => panic!("Expected matchers filter"),
        }

        let (op2, filter2) = &selector.chain[1];
        assert_eq!(op2, &SelectorOperator::Child);
        match filter2 {
            Filter::Matchers(matchers) => {
                assert!(matchers.node_name.is_none());
            }
            _ => panic!("Expected matchers filter"),
        }
    }

    #[test]
    fn test_matchers_with_accessors() {
        let matchers = Matchers::new()
            .with_node_name("dependencies".to_string())
            .with_accessor_matcher(AccessorMatcher::simple(Accessor::property("platform")));

        assert_eq!(matchers.node_name.as_ref().unwrap(), "dependencies");
        assert_eq!(matchers.accessor_matchers.len(), 1);

        match &matchers.accessor_matchers[0] {
            AccessorMatcher::Simple(Accessor::Property(name)) => {
                assert_eq!(name, "platform");
            }
            _ => panic!("Expected simple property accessor"),
        }
    }

    #[test]
    fn test_clone_implementations() {
        let query = Query::simple_node("test");
        let cloned_query = query.clone();
        assert_eq!(query, cloned_query);

        let selector = Selector::simple_node("node");
        let cloned_selector = selector.clone();
        assert_eq!(selector, cloned_selector);

        let matchers = Matchers::new().with_node_name("test".to_string());
        let cloned_matchers = matchers.clone();
        assert_eq!(matchers, cloned_matchers);
    }
}
