# kq - A KDL Query Tool

A command-line tool for querying KDL (KDL Document Language) files using the official KDL Query Language (KQL) specification, built in Rust.

## Features

- **Official KQL Syntax**: Full implementation of the KDL Query Language specification
- **Multiple Output Formats**: Support for KDL, JSON, and YAML output
- **Syntax Highlighting**: Beautiful colorized KDL output with Catppuccin themes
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
kq 'config' file.kdl

# Output as JSON
kq --output json 'config' file.kdl

# Select all elements
kq '[]' file.kdl

# Read from stdin
echo 'node "value"' | kq 'node'

# Limit results
kq --limit 5 '[]' file.kdl

# Disable syntax highlighting
kq --raw 'config' file.kdl
```

### KQL Syntax (Official KDL Query Language)

#### Basic Selectors
- `node` - Select nodes by name
- `[]` - Select all elements
- `top()` - Select from document root

#### Relationship Operators
- `node > child` - Direct children
- `node >> descendant` - All descendants
- `node + sibling` - Immediate next sibling
- `node ++ siblings` - All following siblings

#### Accessors
- `[val()]` - Node values (first value)
- `[val(1)]` - Node value by index
- `[prop("name")]` - Node properties
- `[name()]` - Node names
- `[tag()]` - Type annotations
- `[property]` - Property shorthand

#### Comparisons
- `[val() = "value"]` - Equal
- `[val() != "value"]` - Not equal
- `[val() > 10]` - Greater than
- `[val() < 10]` - Less than
- `[val() >= 10]` - Greater than or equal
- `[val() <= 10]` - Less than or equal
- `[prop("name") ^= "prefix"]` - Starts with
- `[prop("name") $= "suffix"]` - Ends with
- `[prop("name") *= "contains"]` - Contains

#### Combinations
- `selector1 || selector2` - OR operation

### Output Formats

- `--output kdl` (default) - KDL format with syntax highlighting
- `--output json` - JSON format
- `--output yaml` - YAML format

### CLI Options

- `--limit N` - Limit number of results
- `--sort` - Sort results alphabetically
- `--verbose` - Show verbose output
- `--raw` - Disable syntax highlighting and formatting
- `--exit-status` - Exit with error code if no results found
- `--theme THEME` - Syntax highlighting theme (catppuccin-mocha, catppuccin-latte, etc.)

## Architecture

The tool follows a modular architecture:

- **CLI Layer** (`src/cli.rs`) - Command-line argument parsing with `clap`
- **KQL Parser** (`src/query/`) - Parses KQL queries into AST following the official spec
- **Query Executor** (`src/operations/`) - Executes KQL queries against KDL documents
- **Output System** (`src/output/`) - Handles different output formats with syntax highlighting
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
# Get app name from config
kq 'config > name' config.kdl

# Get all features
kq 'feature' config.kdl

# Get enabled features (filtering)
kq 'feature[enabled="true"]' config.kdl

# Get database config as JSON
kq --output json 'database' config.kdl

# Get all top-level nodes
kq '[]' config.kdl

# Get all descendants of config
kq 'config >> []' config.kdl

# Get nodes with specific property values
kq 'feature[prop("enabled") = "true"]' config.kdl

# Combine multiple selectors
kq 'config || environment' config.kdl

# Select by type annotation
kq '(string)' config.kdl

# Get node names
kq '[name()]' config.kdl
```

## Testing

```bash
# Run tests
cargo test

# Test with a simple KDL file
echo 'config { name "my-app" }' | kq 'config > name'
```

## KDL Query Language (KQL) Compliance

This implementation fully complies with the official KDL Query Language specification available at:
https://github.com/kdl-org/kdl/blob/main/QUERY-SPEC.md

All KQL features are supported including:
- Basic selectors and matchers
- Relationship operators (`>`, `>>`, `+`, `++`)
- Accessor functions (`val()`, `prop()`, `name()`, `tag()`)
- Comparison operators (`=`, `!=`, `>`, `<`, `>=`, `<=`, `^=`, `$=`, `*=`)
- Type matchers (`()`, `(type)`)
- OR combinations (`||`)

## Dependencies

- `kdl` - KDL document parsing
- `clap` - Command-line argument parsing
- `miette` - Error reporting and diagnostics
- `serde` - Serialization framework
- `serde_json` / `serde_yaml` - JSON/YAML output formats
- `atty` - Terminal detection for syntax highlighting

## License

MIT OR Apache-2.0