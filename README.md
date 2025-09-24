# kq - A KDL Query Tool

A command-line tool for querying KDL (KDL Document Language) files using a simple query syntax, built in Rust.

## Features

- **Simple Query Syntax**: Use CSS-like selectors to query KDL documents
- **Multiple Output Formats**: Support for KDL, JSON, YAML, text, and pretty-printed output
- **Beautiful Error Messages**: Powered by `miette` for comprehensive error reporting
- **Extensible Architecture**: Modular design for easy extension and maintenance
- **Standard Unix Tool**: Supports stdin/stdout, proper exit codes, and standard CLI conventions

## Installation

```bash
cargo build --release
```

## Usage

### Basic Examples

```bash
# Select all config nodes
kq '.config' file.kdl

# Output as JSON
kq --output json '.config' file.kdl

# Select all nodes (wildcard)
kq '.*' file.kdl

# Read from stdin
echo 'node "value"' | kq '.node'

# Limit results
kq --limit 5 '.*' file.kdl
```

### Query Syntax

- `.node` - Select nodes by name
- `.*` - Select all nodes
- `.node.property` - Select property from nodes (chained selectors)
- `.node[0]` - Select argument by index
- `.node["name"]` - Select named argument
- `.node[prop]` - Filter by property existence
- `.node[prop="val"]` - Filter by property value

### Output Formats

- `--output pretty` (default) - Human-readable output with counts
- `--output text` - Plain text, one item per line
- `--output json` - JSON format
- `--output yaml` - YAML format
- `--output kdl` - KDL format

### CLI Options

- `--limit N` - Limit number of results
- `--sort` - Sort results alphabetically
- `--verbose` - Show verbose output
- `--raw` - Output raw values without formatting
- `--exit-status` - Exit with error code if no results found

## Architecture

The tool follows a modular architecture:

- **CLI Layer** (`src/cli.rs`) - Command-line argument parsing with `clap`
- **Query Parser** (`src/query/`) - Parses query strings into AST
- **Operations Engine** (`src/operations/`) - Executes queries against KDL documents
- **Output Formatters** (`src/output/`) - Handles different output formats
- **Error Handling** (`src/error.rs`) - Beautiful error messages with `miette`

## Example KDL Document

```kdl
config {
    name "my-app"
    version "1.0.0"

    database {
        host "localhost"
        port 5432
    }

    features {
        feature "auth" enabled=true
        feature "logging" enabled=true
    }
}

environment "production" {
    debug false
    log_level "info"
}
```

## Example Queries

```bash
# Get app name
kq '.config.name' config.kdl

# Get all features
kq '.feature' config.kdl

# Get enabled features (filtering)
kq '.feature[enabled=true]' config.kdl

# Get database config as JSON
kq --output json '.database' config.kdl

# Get all top-level nodes
kq '.*' config.kdl
```

## Testing

```bash
# Run tests
cargo test

# Test with example file
kq '.config' examples/sample.kdl
```

## Dependencies

- `kdl` - KDL document parsing
- `clap` - Command-line argument parsing
- `miette` - Error reporting and diagnostics
- `serde` - Serialization framework
- `serde_json` / `serde_yaml` - JSON/YAML output formats

## License

MIT OR Apache-2.0