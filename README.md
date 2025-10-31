# YouTrack CLI

A powerful command-line tool built with Rust for interacting with the YouTrack API. Manage issues, projects, and retrieve user information directly from your terminal.

## Features

- 🔧 **Easy Configuration** - Simple setup with config file or environment variables
- 📋 **Issue Management** - Create, read, update, and search issues
- 📁 **Project Management** - List and retrieve project information
- 👤 **User Information** - Get details about the current authenticated user
- 🚀 **Fast & Reliable** - Built with Rust for performance and reliability

## Installation

### Requirements

- Rust 1.70 or higher
- Cargo (usually installed with Rust)

### Build from Source

```bash
cargo build --release
```

After building, the executable will be located at:
- **Windows**: `target/release/youtrack.exe`
- **Linux/macOS**: `target/release/youtrack`

### Install System-Wide

```bash
cargo install --path .
```

This will install `youtrack` globally on your system.

## Configuration

Before using the CLI, you need to configure your YouTrack connection:

```bash
# Set URL and token together
youtrack config --url https://your-youtrack-instance.com --token YOUR_TOKEN

# Or set them separately
youtrack config --url https://your-youtrack-instance.com
youtrack config --token YOUR_TOKEN
```

The configuration is saved to:
- **Windows**: `%APPDATA%\youtrack-cli\config.toml`
- **Linux/macOS**: `~/.config/youtrack-cli/config.toml`

### Alternative Configuration Methods

#### Environment Variables

You can also use environment variables:

```bash
export YOUTRACK_URL=https://your-youtrack-instance.com
export YOUTRACK_TOKEN=YOUR_TOKEN
```

#### Inline Parameters

Or pass parameters directly to commands:

```bash
youtrack --url https://your-youtrack-instance.com --token YOUR_TOKEN me
```

## Usage

### Commands Overview

#### Configuration

```bash
# View current configuration
youtrack config

# Set YouTrack URL
youtrack config --url https://your-youtrack-instance.com

# Set access token
youtrack config --token YOUR_TOKEN
```

#### User Information

```bash
# Get information about the current authenticated user
youtrack me
```

#### Working with Issues

```bash
# Get an issue by ID
youtrack issue get PROJ-123

# Create a new issue
youtrack issue create --project PROJ --summary "New task" --description "Task description"

# Search for issues
youtrack issue search "State: Unresolved" --limit 10

# Update an issue
youtrack issue update PROJ-123 --summary "Updated title" --description "New description"
```

#### Working with Projects

```bash
# List all projects
youtrack project list

# Get project information
youtrack project get PROJ
```

## Obtaining an Access Token

To use the CLI, you'll need a YouTrack personal access token:

1. Open your YouTrack instance
2. Navigate to **Settings → Users → Personal Tokens**
3. Create a new token
4. Copy the token and use it when configuring the CLI

> **Note**: Keep your token secure and never commit it to version control.

## Usage Examples

### Creating an Issue from the Command Line

```bash
youtrack issue create --project TEST --summary "Bug: form issue" --description "Description of the problem..."
```

### Searching for Unresolved Tasks

```bash
youtrack issue search "State: Unresolved Assignee: me" --limit 20
```

### Getting Information About a Specific Issue

```bash
youtrack issue get TEST-42
```

## Development

### Running in Development Mode

```bash
cargo run -- issue get PROJ-123
```

### Running Tests

```bash
cargo test
```

### Code Quality

```bash
# Lint the code
cargo clippy

# Format the code
cargo fmt
```

## Project Structure

```
youtrack-cli/
├── src/
│   ├── main.rs      # Main entry point and CLI interface
│   ├── api.rs       # YouTrack API client
│   ├── config.rs    # Configuration management
│   └── cli.rs       # CLI command handlers
├── Cargo.toml       # Project dependencies and metadata
└── README.md        # This file
```

## License

MIT
