use kq::{
    KqEngine,
    cli::{self, Cli},
    error::{KqError, Result},
    output::format_output_with_theme,
};
use miette::IntoDiagnostic;
use std::fs::File;
use std::io::{self, BufRead};
use std::process;

fn main() {
    // Set up miette for beautiful error reporting
    miette::set_panic_hook();

    // Parse CLI arguments
    let cli = match cli::utils::parse_and_validate() {
        Ok(cli) => cli,
        Err(err) => {
            eprintln!("Error: {}", err);
            process::exit(1);
        }
    };

    // Run the application
    if let Err(err) = run(cli) {
        eprintln!("{:?}", err);
        process::exit(1);
    }
}

fn run(cli: Cli) -> Result<()> {
    // Read input
    let input = read_input(&cli)?;

    // Create KQ engine
    let engine = KqEngine::from_str(&input)?;

    // Execute query
    let result = engine.query(&cli.query)?;

    // Check if no results and exit_status is set
    if cli.exit_status && result.is_empty() {
        eprintln!("No results found");
        process::exit(1);
    }

    // Apply limit if specified
    let limited_result = if let Some(limit) = cli.limit {
        limit_result(result, limit)
    } else {
        result
    };

    // Sort if requested
    let final_result = if cli.sort {
        sort_result(limited_result)
    } else {
        limited_result
    };

    // Output results
    output_result(&cli, &final_result)?;

    Ok(())
}

fn read_input(cli: &Cli) -> Result<String> {
    if cli.should_read_stdin() {
        // Read from stdin
        let stdin = io::stdin();
        let mut input = String::new();

        if cli.verbose {
            eprintln!("Reading from stdin...");
        }

        for line in stdin.lock().lines() {
            let line = line.into_diagnostic()?;
            input.push_str(&line);
            input.push('\n');
        }

        if input.trim().is_empty() {
            return Err(KqError::execution_error("No input provided").into());
        }

        Ok(input)
    } else {
        // Read from file
        let file_path = cli.get_input_file().unwrap();

        if cli.verbose {
            eprintln!("Reading from file: {}", file_path.display());
        }

        std::fs::read_to_string(file_path).map_err(|e| {
            KqError::IoError {
                path: file_path.clone(),
                source: e,
            }
            .into()
        })
    }
}

fn output_result(cli: &Cli, result: &kq::query::QueryResult) -> Result<()> {
    let format = cli.effective_output_format();
    let theme = cli.get_syntax_theme();

    if cli.should_write_to_file() {
        // Write to file
        let output_path = cli.get_output_file().unwrap();

        if cli.verbose {
            eprintln!("Writing to file: {}", output_path.display());
        }

        let mut file = File::create(output_path).map_err(|e| KqError::IoError {
            path: output_path.clone(),
            source: e,
        })?;

        format_output_with_theme(result, format, &mut file, theme)?;
    } else {
        // Write to stdout
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        format_output_with_theme(result, format, &mut handle, theme)?;
    }

    Ok(())
}

fn limit_result(result: kq::query::QueryResult, limit: usize) -> kq::query::QueryResult {
    let limited_nodes: Vec<_> = result.nodes().iter().take(limit).cloned().collect();
    kq::query::QueryResult::from_nodes(limited_nodes)
}

fn sort_result(result: kq::query::QueryResult) -> kq::query::QueryResult {
    let mut sorted_nodes = result.nodes().to_vec();

    // Sort nodes by name, but handle synthetic nodes specially
    sorted_nodes.sort_by(|a, b| {
        let a_name = a.name().value();
        let b_name = b.name().value();

        // If both are synthetic nodes (value_ or string_), sort by their content
        if (a_name.starts_with("value_") || a_name.starts_with("string_"))
            && (b_name.starts_with("value_") || b_name.starts_with("string_"))
        {
            let a_content = a
                .entries()
                .first()
                .map(|e| value_to_sort_key(e.value()))
                .unwrap_or_default();
            let b_content = b
                .entries()
                .first()
                .map(|e| value_to_sort_key(e.value()))
                .unwrap_or_default();
            a_content.cmp(&b_content)
        } else {
            // Regular node sorting by name
            a_name.cmp(b_name)
        }
    });

    kq::query::QueryResult::from_nodes(sorted_nodes)
}

fn value_to_sort_key(value: &kdl::KdlValue) -> String {
    match value {
        kdl::KdlValue::String(s) => s.clone(),
        kdl::KdlValue::Bool(b) => b.to_string(),
        kdl::KdlValue::Null => "null".to_string(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kdl::{KdlNode, KdlValue};
    use kq::query::QueryResult;

    #[test]
    fn test_limit_result_nodes() {
        let nodes = vec![
            "node1".parse::<KdlNode>().unwrap(),
            "node2".parse::<KdlNode>().unwrap(),
            "node3".parse::<KdlNode>().unwrap(),
        ];
        let result = QueryResult::from_nodes(nodes);
        let limited = limit_result(result, 2);

        assert_eq!(limited.nodes().len(), 2);
    }

    #[test]
    fn test_limit_result_strings() {
        let strings = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let result = QueryResult::from_strings(strings);
        let limited = limit_result(result, 2);

        assert_eq!(limited.nodes().len(), 2);
        // Check that the nodes contain the expected string values
        assert_eq!(
            limited.nodes()[0].entries()[0].value(),
            &KdlValue::String("a".to_string())
        );
        assert_eq!(
            limited.nodes()[1].entries()[0].value(),
            &KdlValue::String("b".to_string())
        );
    }

    #[test]
    fn test_sort_result_strings() {
        let strings = vec!["c".to_string(), "a".to_string(), "b".to_string()];
        let result = QueryResult::from_strings(strings);
        let sorted = sort_result(result);

        assert_eq!(sorted.nodes().len(), 3);
        // Check that the nodes are sorted by their string values
        assert_eq!(
            sorted.nodes()[0].entries()[0].value(),
            &KdlValue::String("a".to_string())
        );
        assert_eq!(
            sorted.nodes()[1].entries()[0].value(),
            &KdlValue::String("b".to_string())
        );
        assert_eq!(
            sorted.nodes()[2].entries()[0].value(),
            &KdlValue::String("c".to_string())
        );
    }

    #[test]
    fn test_sort_result_values() {
        let values = vec![
            KdlValue::String("zebra".to_string()),
            KdlValue::String("alpha".to_string()),
            KdlValue::String("beta".to_string()),
        ];
        let result = QueryResult::from_values(values);
        let sorted = sort_result(result);

        assert_eq!(sorted.nodes().len(), 3);
        assert_eq!(
            value_to_sort_key(sorted.nodes()[0].entries()[0].value()),
            "alpha"
        );
        assert_eq!(
            value_to_sort_key(sorted.nodes()[1].entries()[0].value()),
            "beta"
        );
        assert_eq!(
            value_to_sort_key(sorted.nodes()[2].entries()[0].value()),
            "zebra"
        );
    }

    #[test]
    fn test_value_to_sort_key() {
        assert_eq!(
            value_to_sort_key(&KdlValue::String("test".to_string())),
            "test"
        );
        assert_eq!(value_to_sort_key(&KdlValue::Bool(true)), "true");
        assert_eq!(value_to_sort_key(&KdlValue::Null), "null");
    }

    #[test]
    fn test_limit_zero() {
        let strings = vec!["a".to_string(), "b".to_string()];
        let result = QueryResult::from_strings(strings);
        let limited = limit_result(result, 0);

        assert!(limited.nodes().is_empty());
    }

    #[test]
    fn test_limit_larger_than_data() {
        let strings = vec!["a".to_string(), "b".to_string()];
        let result = QueryResult::from_strings(strings);
        let limited = limit_result(result, 10);

        assert_eq!(limited.nodes().len(), 2);
    }

    #[test]
    fn test_sort_empty_result() {
        let result = QueryResult::empty();
        let sorted = sort_result(result);

        assert!(sorted.is_empty());
    }
}
