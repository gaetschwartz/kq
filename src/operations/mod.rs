mod executor;
mod selector_ops;

pub use selector_ops::*;

use crate::error::Result;
use crate::query::{Query, QueryResult, Selector};
use kdl::KdlDocument;

/// Execute a KQL query against a KDL document
pub fn execute(document: &KdlDocument, query: &Query) -> Result<QueryResult> {
    let mut executor = QueryExecutor::new(document);
    executor.execute_query(query)
}

/// Main query executor that maintains state during execution
pub struct QueryExecutor<'a> {
    document: &'a KdlDocument,
}

impl<'a> QueryExecutor<'a> {
    pub fn new(document: &'a KdlDocument) -> Self {
        Self { document }
    }

    pub fn execute_query(&mut self, query: &Query) -> Result<QueryResult> {
        if query.selectors.is_empty() {
            return Ok(QueryResult::empty());
        }

        let mut all_results = Vec::new();

        // Execute all selectors in the query (joined by ||)
        for selector in &query.selectors {
            let result = self.execute_selector(selector)?;
            all_results.extend(result.nodes().iter().cloned());
        }

        Ok(QueryResult::from_nodes(all_results))
    }

    /// Execute a complete selector (filter + chain)
    fn execute_selector(&self, selector: &Selector) -> Result<QueryResult> {
        // Start by executing the initial filter
        let mut current_result = self.execute_filter(&selector.filter)?;

        // Apply the chain of operations
        for (operator, filter) in &selector.chain {
            current_result = self.execute_chained_operation(operator, filter, &current_result)?;
        }

        Ok(current_result)
    }

    /// Execute a single filter
    fn execute_filter(&self, filter: &crate::query::Filter) -> Result<QueryResult> {
        use crate::query::Filter;

        match filter {
            Filter::Top => {
                // Return document root (which contains all top-level nodes but is marked as root)
                Ok(QueryResult::document_root(self.document))
            }
            Filter::Matchers(matchers) => {
                // Search through ALL nodes in the document, not just top-level ones
                // This is crucial for queries like "dependencies[platform]" to work correctly
                let all_nodes = self.collect_all_document_nodes();
                self.execute_matchers(matchers, &QueryResult::from_nodes(all_nodes))
            }
        }
    }

    /// Execute matchers against a set of candidate nodes
    fn execute_matchers(
        &self,
        matchers: &crate::query::Matchers,
        candidates: &QueryResult,
    ) -> Result<QueryResult> {
        let mut result_nodes = Vec::new();

        for node in candidates.nodes() {
            if self.node_matches_matchers(node, matchers)? {
                result_nodes.push(node.clone());
            }
        }

        Ok(QueryResult::from_nodes(result_nodes))
    }

    /// Check if a node matches the given matchers
    fn node_matches_matchers(
        &self,
        node: &kdl::KdlNode,
        matchers: &crate::query::Matchers,
    ) -> Result<bool> {
        use crate::query::{TypeMatcher, Accessor};

        // Special case: if we have no node name, no type matcher, and only an empty accessor matcher,
        // this represents "[]" which should match all elements
        if matchers.node_name.is_none()
            && matchers.type_matcher.is_none()
            && matchers.accessor_matchers.len() == 1 {
            if let Some(accessor_matcher) = matchers.accessor_matchers.first() {
                if let crate::query::AccessorMatcher::Simple(Accessor::Values) = accessor_matcher {
                    return Ok(true); // [] matches all elements
                }
            }
        }

        // Check type matcher
        if let Some(type_matcher) = &matchers.type_matcher {
            match type_matcher {
                TypeMatcher::Any => {
                    // Node must have a type annotation
                    if node.ty().is_none() {
                        return Ok(false);
                    }
                }
                TypeMatcher::Specific(expected_type) => {
                    if let Some(node_type) = node.ty() {
                        if node_type.value() != expected_type {
                            return Ok(false);
                        }
                    } else {
                        return Ok(false);
                    }
                }
            }
        }

        // Check node name
        if let Some(expected_name) = &matchers.node_name {
            if node.name().value() != expected_name {
                return Ok(false);
            }
        }

        // Check accessor matchers
        for accessor_matcher in &matchers.accessor_matchers {
            if !self.node_matches_accessor_matcher(node, accessor_matcher)? {
                return Ok(false);
            }
        }

        Ok(true)
    }

    /// Check if a node matches a single accessor matcher
    fn node_matches_accessor_matcher(
        &self,
        node: &kdl::KdlNode,
        matcher: &crate::query::AccessorMatcher,
    ) -> Result<bool> {
        use crate::query::AccessorMatcher;

        match matcher {
            AccessorMatcher::Simple(accessor) => {
                // Just check if the accessor exists/is valid for this node
                self.accessor_exists(node, accessor)
            }
            AccessorMatcher::Comparison {
                accessor,
                operator,
                value,
            } => {
                // Get the value from the accessor and compare
                if let Some(node_value) = self.get_accessor_value(node, accessor)? {
                    self.compare_values(&node_value, operator, value)
                } else {
                    Ok(false)
                }
            }
        }
    }

    /// Execute a chained operation (>, >>, +, ++)
    fn execute_chained_operation(
        &self,
        operator: &crate::query::SelectorOperator,
        filter: &crate::query::Filter,
        current_result: &QueryResult,
    ) -> Result<QueryResult> {
        use crate::query::SelectorOperator;

        match operator {
            SelectorOperator::Child => {
                // Direct children only
                self.execute_child_operation(filter, current_result)
            }
            SelectorOperator::Descendant => {
                // All descendants (recursive)
                self.execute_descendant_operation(filter, current_result)
            }
            SelectorOperator::ImmediateSibling => {
                // Next sibling only
                self.execute_immediate_sibling_operation(filter, current_result)
            }
            SelectorOperator::FollowingSibling => {
                // All following siblings
                self.execute_following_sibling_operation(filter, current_result)
            }
        }
    }

    /// Execute child selector (>)
    fn execute_child_operation(
        &self,
        filter: &crate::query::Filter,
        current_result: &QueryResult,
    ) -> Result<QueryResult> {
        let mut child_candidates = Vec::new();

        // Special handling: if current_result came from top(), we should look at
        // top-level nodes as the children of the document root
        if current_result.is_document_root() {
            // The children of top() are the top-level nodes of the document
            child_candidates.extend(self.document.nodes().iter().cloned());
        } else {
            // Collect all direct children of nodes in current result
            for node in current_result.nodes() {
                if let Some(children) = node.children() {
                    child_candidates.extend(children.nodes().iter().cloned());
                }
            }
        }

        // Apply the filter to the child candidates
        let candidates_result = QueryResult::from_nodes(child_candidates);
        self.execute_filter_on_candidates(filter, &candidates_result)
    }

    /// Execute descendant selector (>>)
    fn execute_descendant_operation(
        &self,
        filter: &crate::query::Filter,
        current_result: &QueryResult,
    ) -> Result<QueryResult> {
        let mut all_descendants = Vec::new();

        // Collect all descendants of nodes in current result
        for node in current_result.nodes() {
            self.collect_all_descendants(node, &mut all_descendants);
        }

        // Apply the filter to the descendant candidates
        let candidates_result = QueryResult::from_nodes(all_descendants);
        self.execute_filter_on_candidates(filter, &candidates_result)
    }

    /// Execute immediate sibling selector (+)
    fn execute_immediate_sibling_operation(
        &self,
        filter: &crate::query::Filter,
        current_result: &QueryResult,
    ) -> Result<QueryResult> {
        let mut sibling_candidates = Vec::new();

        // For each node in current result, find its immediate next sibling
        for node in current_result.nodes() {
            if let Some(next_sibling) = self.find_immediate_sibling(node) {
                sibling_candidates.push(next_sibling);
            }
        }

        // Apply the filter to the sibling candidates
        let candidates_result = QueryResult::from_nodes(sibling_candidates);
        self.execute_filter_on_candidates(filter, &candidates_result)
    }

    /// Execute following sibling selector (++)
    fn execute_following_sibling_operation(
        &self,
        filter: &crate::query::Filter,
        current_result: &QueryResult,
    ) -> Result<QueryResult> {
        let mut sibling_candidates = Vec::new();

        // For each node in current result, find all following siblings
        for node in current_result.nodes() {
            let following_siblings = self.find_following_siblings(node);
            sibling_candidates.extend(following_siblings);
        }

        // Apply the filter to the sibling candidates
        let candidates_result = QueryResult::from_nodes(sibling_candidates);
        self.execute_filter_on_candidates(filter, &candidates_result)
    }

    /// Apply a filter to a set of candidate nodes
    fn execute_filter_on_candidates(
        &self,
        filter: &crate::query::Filter,
        candidates: &QueryResult,
    ) -> Result<QueryResult> {
        use crate::query::Filter;

        match filter {
            Filter::Top => {
                // Top can't be used in chained operations
                Ok(QueryResult::empty())
            }
            Filter::Matchers(matchers) => self.execute_matchers(matchers, candidates),
        }
    }

    /// Collect all nodes in the document recursively (including top-level and all descendants)
    fn collect_all_document_nodes(&self) -> Vec<kdl::KdlNode> {
        let mut all_nodes = Vec::new();

        // Add top-level nodes
        all_nodes.extend(self.document.nodes().iter().cloned());

        // Add all descendants recursively
        for node in self.document.nodes() {
            self.collect_all_descendants(node, &mut all_nodes);
        }

        all_nodes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query::Query;

    #[test]
    fn test_execute_simple_node_query() {
        let kdl = r#"
            node "value" {
                child 42
            }
            other "test"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let query = Query::simple_node("node");
        let result = execute(&kdl, &query).unwrap();

        assert_eq!(result.len(), 1);
        assert_eq!(result.nodes()[0].name().value(), "node");
    }

    #[test]
    fn test_execute_all_elements_query() {
        let kdl = r#"
            node1 "value1"
            node2 "value2"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let query = Query::all();
        let result = execute(&kdl, &query).unwrap();

        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_execute_nonexistent_node() {
        let kdl = r#"
            node "value"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let query = Query::simple_node("missing");
        let result = execute(&kdl, &query).unwrap();

        assert!(result.is_empty());
    }

    #[test]
    fn test_execute_top_query() {
        let kdl = r#"
            node1 "value1"
            node2 "value2"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let query = Query::top();
        let result = execute(&kdl, &query).unwrap();

        assert_eq!(result.len(), 2);
    }
}