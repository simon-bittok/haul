use std::{
    fmt::{self, Display, Formatter},
    process::ExitStatus,
};

use inquire::{Select, Text};
use inquire_derive::Selectable;

use crate::Result;

#[derive(Debug)]
pub struct App {
    command: String,
    args: Vec<String>,
}

impl App {
    pub fn new() -> Self {
        Self {
            command: "cargo".to_string(),
            args: vec!["new".into()],
        }
    }

    pub fn set_arg(&mut self, arg: String) {
        self.args.push(arg);
    }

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

        Ok(output)
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, Selectable)]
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
