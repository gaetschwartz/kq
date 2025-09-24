# kq Examples

This directory contains example KDL files and usage examples for the `kq` tool.

## Sample KDL File

The `sample.kdl` file contains a typical application configuration with:
- Database configuration
- Server settings
- Feature flags
- Environment-specific settings
- User definitions

## Example Queries

Here are some example queries you can run against `sample.kdl`:

### Basic Node Selection
```bash
# Select all config nodes
kq '.config' examples/sample.kdl

# Select all environment nodes
kq '.environment' examples/sample.kdl

# Select all user nodes
kq '.user' examples/sample.kdl
```

### Property Access
```bash
# Get the application name
kq '.config.name' examples/sample.kdl

# Get database host
kq '.database.host' examples/sample.kdl

# Get server port
kq '.server.port' examples/sample.kdl
```

### Filtering
```bash
# Find environments with debug enabled
kq '.environment[debug=true]' examples/sample.kdl

# Find features that are enabled
kq '.feature[enabled=true]' examples/sample.kdl

# Find users with admin role
kq '.user[role="admin"]' examples/sample.kdl
```

### Output Formats
```bash
# Output as JSON
kq --output json '.config' examples/sample.kdl

# Output as YAML
kq --output yaml '.users' examples/sample.kdl

# Raw text output
kq --output text '.user.email' examples/sample.kdl
```

### Advanced Queries
```bash
# Get all node names
kq '.*' examples/sample.kdl

# Limit results
kq --limit 2 '.user' examples/sample.kdl

# Sort results
kq --sort '.environment' examples/sample.kdl
```

## Testing the Implementation

You can test the basic functionality with these commands:

```bash
# Build the project
cargo build

# Run basic tests
cargo test

# Test CLI with sample file
./target/debug/kq '.config.name' examples/sample.kdl

# Test with stdin
echo 'test "value"' | ./target/debug/kq '.test'
```