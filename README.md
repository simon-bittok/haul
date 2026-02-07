# Haul: Interactive Rust Project Initialiser

## Overview

**Haul** is an opinionated, interactive Rust project initializer that streamlines
the creation of new Rust projects with a well-structured foundation.
Instead of manually setting up directories and boilerplate files,
Haul guides you through an interactive terminal interface to create projects
tailored to your needs.

## Features

- **Interactive Setup** - Choose your project type, name, and Git initialisation
through a friendly TUI
- **Opinionated Structure** - Automatically generates a clean, organized project
structure
- **Binary Project Support** - Sets up binary projects with `bin/`, `error/`, and
modular organisation
- **Library Project Support** - Creates library projects with standard Rust conventions
- **Zero Configuration** - Works out of the box with sensible defaults

## Installation

```bash
cargo install haul
```

Or build from source:

```bash
git clone https://github.com/yourusername/haul.git
cd haul
cargo install --path .
```

## Usage

Simply run:

```bash
haul
```

You'll be guided through an interactive setup:

1. **Choose a project type**: Binary or Library
2. **Enter project name**: Your project's name
3. **Git initialization**: Whether to initialize a Git repository

That's it! Haul will create your project with all necessary files and folders.

### Example Session

```sh
? Choose a project type: › Binary
? Project name: › my-app
? Should we initialize a git repository? › Yes

     Created binary (application) `my-awesome-app` package
```

## Project Structure

### Binary Projects

When you create a binary project, Haul generates the following structure:

```sh
my-app/
├── src/
│   ├── bin/
│   │   └── main.rs          # Application entry point
│   ├── error/
│   │   └── mod.rs           # Error handling module
│   ├── app.rs               # Application logic
│   └── lib.rs               # Library root (imports app and error modules)
├── Cargo.lock
├── Cargo.toml
└── README.md
```

**Key Files:**

- `src/bin/main.rs` - Your application's entry point
- `src/lib.rs` - Exposes internal modules (`app` and `error`)
- `src/app.rs` - Contains your main application logic
- `src/error/mod.rs` - Centralized error handling

### Library Projects

Library projects follow the standard Rust library structure:

```sh
my-lib/
├── src/
│   └── lib.rs               # Library entry point
├── Cargo.lock
├── Cargo.toml
└── README.md
```

## Philosophy

Haul follows these principles:

- **Convention over Configuration** - Sensible defaults that work for most Rust projects
- **Modular Organization** - Separates concerns with dedicated modules for errors and application logic
- **Binary-Library Hybrid** - Binary projects include a library component for better testability and code reuse
- **Developer Experience** - Interactive prompts make project creation intuitive and fast

## Why Haul?

While `cargo new` is great for basic projects, Haul goes further by:

- Creating a more organized structure for binary applications
- Setting up error handling modules from the start
- Establishing a pattern that scales as your project grows
- Reducing the initial boilerplate you'd otherwise write manually

## Dependencies

Haul is built with minimal, high-quality dependencies:

- **[inquire](https://github.com/mikaelmello/inquire)** - Library for building interactive terminal prompts
- **[inquire-derive](https://crates.io/crates/inquire-derive)** - Derive macros for inquire integration
- **[thiserror](https://github.com/dtolnay/thiserror)** - Ergonomic error handling with derive macros
