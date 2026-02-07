//! This module provides an interactive terminal user interface (TUI) for creating new Rust projects with
//! customisable project structures. It wraps the cargo new command and extends it with automatic initialization
//! of common project directories and files.
//!

use std::{
    env,
    fmt::{self, Display, Formatter},
    fs,
    process::ExitStatus,
};

use inquire::{Select, Text};
use inquire_derive::Selectable;

use crate::Result;

/// The main application structure that manages the interactive project creation workflow.
///
/// `App` wraps the `cargo new` command and provides an interactive interface for creating
/// Rust projects with customized configurations and directory structures.
///
/// # Fields
///
/// * `command` - The base command to execute (defaults to `"cargo"`)
/// * `args` - Command-line arguments passed to cargo (initialized with `["new"]`)
///
#[derive(Debug)]
pub struct App {
    command: String,
    args: Vec<String>,
}

impl App {
    /// Creates a new `App` instance with default values.
    ///
    /// The app is initialized with:
    /// - `command`: `"cargo"`
    /// - `args`: `["new"]`
    ///
    pub fn new() -> Self {
        Self {
            command: "cargo".to_string(),
            args: vec!["new".into()],
        }
    }

    /// Appends a command-line argument to the internal args vector.
    ///
    /// # Parameters
    ///
    /// * `arg` - The argument to add to the cargo command
    ///
    /// # Examples
    ///
    /// ```
    /// let mut app = App::new();
    /// app.set_arg("--lib".to_string());
    /// ```
    pub fn set_arg(&mut self, arg: String) {
        self.args.push(arg);
    }

    /// Executes the interactive project creation workflow.
    ///
    /// This method prompts the user for:
    /// 1. Project type (Binary or Library)
    /// 2. Project name
    /// 3. Git repository initialization preference
    ///
    /// After collecting input, it runs `cargo new` with the specified configuration.
    /// If creating a binary project, it automatically initialises an opinionated
    /// directory structure.
    ///
    /// # Returns
    ///
    /// Returns an [`ExitStatus`] indicating the success or failure of the cargo command.
    ///
    /// # Errors
    ///
    /// This function will return an error if:
    /// * An `inquire::error::InquireError` occurs during user input prompts
    /// * An Input/Output error occurs during file operations or command execution
    ///
    /// # Examples
    ///
    /// ```no_run
    /// let mut app = App::new();
    /// let status = app.run()?;
    ///
    /// if status.success() {
    ///     println!("Project created successfully!");
    /// }
    /// ```
    pub fn run(&mut self) -> Result<ExitStatus> {
        let project_type = ProjectType::select("Choose a project type:").prompt()?;

        match project_type {
            ProjectType::Binary => self.set_arg("--bin".into()),
            ProjectType::Library => self.set_arg("--lib".into()),
        }

        let project_name = Text::new("Project name:").prompt()?;

        self.set_arg(project_name.trim().into());

        let vcs =
            Select::new("Should we initialise a git repository?", vec![true, false]).prompt()?;

        if !vcs {
            self.set_arg("--vcs=none".into())
        }

        let output = std::process::Command::new(&self.command)
            .args(&self.args)
            .status()?;

        if project_type == ProjectType::Binary {
            self.init_binary_project(&project_name)?;
        }

        Ok(output)
    }

    /// Initialises a binary (`bin`) project with an opinionated directory structure.
    ///
    /// This method creates vital directories and files, and moves the `main.rs` file
    /// to a newly created `bin` directory.
    ///
    /// # Directory Structure Created
    ///
    /// ```text
    /// project_name/
    /// ├── src/
    /// │   ├── bin/
    /// │   │   └── main.rs (moved from src/)
    /// │   ├── lib.rs
    /// │   ├── app.rs
    /// │   ├── error/
    /// │   │   └── mod.rs
    /// │   └── mod.rs
    /// ```
    ///
    /// # Files Created
    ///
    /// * `src/lib.rs` - Library root with module declarations
    /// * `src/app.rs` - Application logic module
    /// * `src/error/mod.rs` - Error handling module
    /// * `src/mod.rs` - Additional module file
    ///
    /// # File Contents
    ///
    /// `src/lib.rs` is initialized with:
    /// ```rust,ignore
    /// pub(crate) mod app;
    /// pub(crate) mod error;
    /// ```
    ///
    /// # Parameters
    ///
    /// * `name` - The name of the project
    ///
    /// # Errors
    ///
    /// This function will return an error if:
    /// * An input-output error occurs during directory creation
    /// * File creation fails
    /// * File moving operations fail
    ///
    /// # Examples
    ///
    /// ```no_run
    /// let app = App::new();
    /// app.init_binary_project("my_project")?;
    /// ```
    fn init_binary_project(&self, name: &str) -> Result<()> {
        let base_path = env::current_dir()?;
        let project_dir = base_path.join(name);
        let src_dir = project_dir.join("src");
        let bin_dir = src_dir.join("bin");

        fs::create_dir(&bin_dir)?;

        fs::rename(src_dir.join("main.rs"), bin_dir.join("main.rs"))?;

        fs::File::create(src_dir.join("lib.rs"))?;
        fs::File::create(src_dir.join("app.rs"))?;

        fs::create_dir(src_dir.join("error"))?;

        fs::File::create(src_dir.join("error/mod.rs"))?;

        fs::write(
            src_dir.join("lib.rs"),
            "pub(crate) mod app;\npub(crate) mod error;",
        )?;

        Ok(())
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

/// Represents the type of Rust project to create.
///
/// # Variants
///
/// * `Binary` - A binary (executable) project with a `main.rs` entry point
/// * `Library` - A library project with a `lib.rs` entry point
///
/// # Examples
///
/// ```
/// use haul::ProjectType;
///
/// let pt = ProjectType::Binary;
/// println!("{}", pt); // Prints: "binary"
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Selectable, Eq)]
pub enum ProjectType {
    Binary,
    Library,
}

impl Display for ProjectType {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Binary => "binary",
            Self::Library => "library",
        }
        .fmt(f)
    }
}
