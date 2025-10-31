use clap::Subcommand;
use colored::*;
use anyhow::Result;
use crate::api::YouTrackClient;
use crate::config::Config;

#[derive(Subcommand)]
pub enum IssueCommands {
    /// List unresolved issues
    List {
        /// Limit number of results
        #[arg(short, long, default_value = "20")]
        limit: usize,
        /// Show only my assigned issues
        #[arg(long)]
        my: bool,
    },
    /// Get issue by ID
    Get {
        /// Issue ID (e.g., PROJ-123)
        issue_id: String,
    },
    /// Create a new issue
    Create {
        /// Project ID
        #[arg(short, long)]
        project: String,
        /// Issue summary
        #[arg(short, long)]
        summary: String,
        /// Issue description
        #[arg(short, long)]
        description: Option<String>,
    },
    /// Search for issues
    Search {
        /// Search query
        query: String,
        /// Limit number of results
        #[arg(short, long)]
        limit: Option<usize>,
    },
    /// Update an issue
    Update {
        /// Issue ID
        issue_id: String,
        /// New summary
        #[arg(short, long)]
        summary: Option<String>,
        /// New description
        #[arg(short, long)]
        description: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum ProjectCommands {
    /// List all projects
    List,
    /// Get project by ID
    Get {
        /// Project ID
        project_id: String,
    },
}

pub fn handle_config(config: &mut Config, url: Option<String>, token: Option<String>) -> Result<()> {
    let mut changed = false;

    if let Some(u) = url {
        config.url = Some(u);
        changed = true;
        println!("{} URL configured", "✓".green());
    }

    if let Some(t) = token {
        config.token = Some(t);
        changed = true;
        println!("{} Token configured", "✓".green());
    }

    if changed {
        config.save()?;
        println!("{} Configuration saved", "✓".green());
    } else {
        println!("Current configuration:");
        if let Some(ref u) = config.url {
            println!("  URL: {}", u);
        } else {
            println!("  URL: {}", "not set".red());
        }
        if config.token.is_some() {
            println!("  Token: {}", "***".green());
        } else {
            println!("  Token: {}", "not set".red());
        }
    }

    Ok(())
}

pub fn handle_issue_command(client: &YouTrackClient, command: IssueCommands) -> Result<()> {
    let rt = tokio::runtime::Runtime::new().unwrap();
    
    match command {
        IssueCommands::List { limit, my } => {
            let query = if my {
                "#Unresolved Assignee: me".to_string()
            } else {
                "#Unresolved".to_string()
            };
            
            let issues = rt.block_on(client.search_issues(&query, Some(limit)))?;
            
            if my {
                println!("{} Мои задачи ({}):\n", "👤".bold(), issues.len().to_string().cyan());
                if issues.is_empty() {
                    println!("У вас нет незавершенных задач.");
                } else {
                    for issue in issues {
                        print_issue(&issue);
                        println!();
                    }
                }
            } else {
                println!("{} Актуальные задачи ({}):\n", "📋".bold(), issues.len().to_string().cyan());
                if issues.is_empty() {
                    println!("Нет незавершенных задач.");
                } else {
                    for issue in issues {
                        print_issue(&issue);
                        println!();
                    }
                }
            }
        }
        IssueCommands::Get { issue_id } => {
            let issue = rt.block_on(client.get_issue(&issue_id))?;
            print_issue(&issue);
        }
        IssueCommands::Create { project, summary, description } => {
            let issue = rt.block_on(client.create_issue(&project, &summary, description.as_deref()))?;
            println!("{} Issue created successfully!", "✓".green());
            print_issue(&issue);
        }
        IssueCommands::Search { query, limit } => {
            let issues = rt.block_on(client.search_issues(&query, limit))?;
            println!("Found {} issue(s):\n", issues.len().to_string().cyan());
            for issue in issues {
                print_issue(&issue);
                println!();
            }
        }
        IssueCommands::Update { issue_id, summary, description } => {
            let issue = rt.block_on(client.update_issue(&issue_id, summary.as_deref(), description.as_deref()))?;
            println!("{} Issue updated successfully!", "✓".green());
            print_issue(&issue);
        }
    }

    Ok(())
}

pub fn handle_project_command(client: &YouTrackClient, command: ProjectCommands) -> Result<()> {
    let rt = tokio::runtime::Runtime::new().unwrap();
    
    match command {
        ProjectCommands::List => {
            let projects = rt.block_on(client.get_projects())?;
            println!("Projects:\n");
            for project in projects {
                print_project(&project);
                println!();
            }
        }
        ProjectCommands::Get { project_id } => {
            let project = rt.block_on(client.get_project(&project_id))?;
            print_project(&project);
        }
    }

    Ok(())
}

pub fn handle_me(client: &YouTrackClient) -> Result<()> {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let user = rt.block_on(client.get_current_user())?;
    
    println!("Current user:");
    if let Some(ref id) = user.id {
        println!("  ID: {}", id);
    }
    if let Some(ref login) = user.login {
        println!("  Login: {}", login.cyan());
    }
    if let Some(ref name) = user.full_name {
        println!("  Name: {}", name);
    }
    if let Some(ref email) = user.email {
        println!("  Email: {}", email);
    }

    Ok(())
}

fn print_issue(issue: &crate::api::Issue) {
    if let Some(ref id) = issue.id_readable {
        println!("{} {}", "Issue:".bold(), id.cyan().bold());
    }
    if let Some(ref summary) = issue.summary {
        println!("  Summary: {}", summary);
    }
    if let Some(ref project) = issue.project {
        if let Some(ref name) = project.name {
            println!("  Project: {}", name.cyan());
        }
    }
    if let Some(ref desc) = issue.description {
        if !desc.is_empty() {
            println!("  Description: {}", desc);
        }
    }
    if let Some(created) = issue.created {
        let date = chrono::DateTime::from_timestamp(created / 1000, 0)
            .map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
            .unwrap_or_else(|| created.to_string());
        println!("  Created: {}", date);
    }
}

fn print_project(project: &crate::api::Project) {
    if let Some(ref id) = project.id {
        println!("{} {}", "Project ID:".bold(), id.cyan());
    }
    if let Some(ref name) = project.name {
        println!("  Name: {}", name);
    }
    if let Some(ref short_name) = project.short_name {
        println!("  Short Name: {}", short_name.cyan());
    }
}

