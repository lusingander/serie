mod app;
mod check;
mod color;
mod config;
mod event;
mod external;
mod git;
mod graph;
mod keybind;
mod protocol;
mod search;
mod view;
mod widget;

#[cfg(test)]
#[path = "tests/mailmap.rs"]
mod mailmap_tests;

#[cfg(test)]
mod test_support;

use std::{convert::Infallible, path::PathBuf, rc::Rc, str::FromStr};

use clap::{Parser, ValueEnum};
use serde::Deserialize;

use crate::{
    app::{App, Ret},
    graph::GraphImageManager,
};

/// Serie - A rich git commit graph in your terminal, like magic 📚
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Directory to open
    #[arg(short = 'C', long, value_name = "PATH", default_value = ".")]
    repo: PathBuf,

    /// Maximum number of commits to render
    #[arg(short = 'n', long, value_name = "NUMBER")]
    max_count: Option<usize>,

    /// Image protocol to render graph [default: auto]
    #[arg(short, long, value_name = "TYPE")]
    protocol: Option<ImageProtocolType>,

    /// Commit ordering algorithm [default: chrono]
    #[arg(short, long, value_name = "TYPE")]
    order: Option<CommitOrderType>,

    /// Commit graph image cell width [default: auto]
    #[arg(short, long, value_name = "TYPE")]
    graph_width: Option<GraphWidthType>,

    /// Commit graph image edge style [default: rounded]
    #[arg(short = 's', long, value_name = "TYPE")]
    graph_style: Option<GraphStyle>,

    /// Enable antialiasing for commit graph images
    #[arg(long, conflicts_with = "no_graph_antialias")]
    graph_antialias: bool,

    /// Disable antialiasing for commit graph images
    #[arg(long, conflicts_with = "graph_antialias")]
    no_graph_antialias: bool,

    /// Initial selection of commit [default: latest]
    #[arg(short, long, value_name = "TYPE")]
    initial_selection: Option<InitialSelection>,

    /// Primary branch to keep on the leftmost column
    #[arg(short = 'b', long, value_name = "BRANCH")]
    primary_branch: Option<String>,

    /// When displaying stash refs, simplify the graph
    #[arg(long, conflicts_with = "no_simplify_stash")]
    simplify_stash: bool,

    /// When displaying stash refs, do not simplify the graph
    #[arg(long, conflicts_with = "simplify_stash")]
    no_simplify_stash: bool,

    #[command(flatten)]
    revision_options: Option<RevisionArgs>,
}

impl Args {
    fn resolve_graph_antialias(&self, configured: Option<bool>) -> bool {
        if self.graph_antialias {
            true
        } else if self.no_graph_antialias {
            false
        } else {
            configured.unwrap_or(false)
        }
    }

    fn resolve_simplify_stashes(&self, configured: bool) -> bool {
        if self.no_simplify_stash {
            false
        } else {
            self.simplify_stash || configured
        }
    }
}

/// Revision selection options
#[derive(Parser, Debug)]
#[command(next_help_heading = "Revision selection options")]
struct RevisionArgs {
    /// Include all refs under `refs/head` in the selection.
    /// If a glob pattern is used, limit to matching branches.
    #[arg(long, value_name = "PATTERN", num_args=0..=1, default_missing_value = RefPattern::STR_ALL)]
    branches: Vec<RefPattern>,

    /// Include all refs under `refs/remotes` in the selection.
    /// If a glob pattern is used, limit to matching remote branches.
    #[arg(long, value_name = "PATTERN", num_args=0..=1, default_missing_value = RefPattern::STR_ALL)]
    remotes: Vec<RefPattern>,

    /// Include all refs under `refs/tags` in the selection.
    /// If a glob pattern is used, limit to matching tags.
    #[arg(long, value_name = "PATTERN", num_args=0..=1, default_missing_value = RefPattern::STR_ALL)]
    tags: Vec<RefPattern>,

    /// Include all refs matching the glob pattern.
    #[arg(long, value_name = "PATTERN")]
    glob: Vec<RefPattern>,

    /// Include all refs in the selection
    #[arg(long)]
    all: bool,

    /// Include stash refs in the selection
    #[arg(long, conflicts_with = "no_stash")]
    stash: bool,

    /// Don't include stash refs in the selection
    #[arg(long, conflicts_with = "stash")]
    no_stash: bool,

    /// Revision (range) to include in the log
    #[arg(value_name = "REVISION RANGE")]
    revision_ranges: Vec<String>,
}

impl Default for RevisionArgs {
    fn default() -> Self {
        Self {
            branches: vec![RefPattern::All],
            tags: vec![RefPattern::All],
            remotes: vec![RefPattern::All],
            glob: vec![],
            revision_ranges: vec![],
            all: false,
            stash: true,
            no_stash: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum RefPattern {
    All,
    Pattern(String),
}

impl RefPattern {
    const STR_ALL: &str = "*";

    fn merge<T: AsRef<[Self]>>(value: T) -> Option<git::RefMatch> {
        use git::RefMatch;
        let value = value.as_ref();
        if value.len() < 1 {
            return None;
        }
        let mut patterns = Vec::with_capacity(value.len());
        for p in value {
            match p {
                RefPattern::All => return Some(RefMatch::All),
                RefPattern::Pattern(p) => patterns.push(p.to_owned()),
            }
        }
        Some(RefMatch::Glob(patterns))
    }
}

impl FromStr for RefPattern {
    type Err = Infallible;
    fn from_str(s: &str) -> std::result::Result<RefPattern, Infallible> {
        if s.is_empty() || s == Self::STR_ALL {
            Ok(Self::All)
        } else {
            Ok(Self::Pattern(s.to_owned()))
        }
    }
}

impl From<RevisionArgs> for git::RevListOptions {
    fn from(opts: RevisionArgs) -> Self {
        git::RevListOptions {
            branch_refs: RefPattern::merge(opts.branches),
            tag_refs: RefPattern::merge(opts.tags),
            remote_refs: RefPattern::merge(opts.remotes),
            refs: if opts.all {
                Some(git::RefMatch::All)
            } else {
                RefPattern::merge(opts.glob)
            },
            revisions: opts.revision_ranges.clone(),
            stash: if opts.no_stash {
                false
            } else {
                opts.stash || opts.all
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum ImageProtocolType {
    Auto,
    Iterm,
    Kitty,
    KittyUnicode,
}

impl From<Option<ImageProtocolType>> for protocol::ImageProtocol {
    fn from(protocol: Option<ImageProtocolType>) -> Self {
        match protocol {
            Some(ImageProtocolType::Auto) => protocol::auto_detect(),
            Some(ImageProtocolType::Iterm) => protocol::ImageProtocol::Iterm2,
            Some(ImageProtocolType::Kitty) => protocol::ImageProtocol::Kitty,
            Some(ImageProtocolType::KittyUnicode) => protocol::ImageProtocol::KittyUnicode {
                tmux: protocol::detect_tmux(),
            },
            None => protocol::auto_detect(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
enum CommitOrderType {
    Chrono,
    Topo,
}

impl From<Option<CommitOrderType>> for git::SortCommit {
    fn from(order: Option<CommitOrderType>) -> Self {
        match order {
            Some(CommitOrderType::Chrono) => git::SortCommit::Chronological,
            Some(CommitOrderType::Topo) => git::SortCommit::Topological,
            None => git::SortCommit::Chronological,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
enum GraphWidthType {
    Auto,
    Double,
    Single,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
enum GraphStyle {
    Rounded,
    Angular,
    Curved,
}

impl From<Option<GraphStyle>> for graph::GraphStyle {
    fn from(style: Option<GraphStyle>) -> Self {
        match style {
            Some(GraphStyle::Rounded) => graph::GraphStyle::Rounded,
            Some(GraphStyle::Angular) => graph::GraphStyle::Angular,
            Some(GraphStyle::Curved) => graph::GraphStyle::Curved,
            None => graph::GraphStyle::Rounded,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
enum InitialSelection {
    Latest,
    Head,
}

impl From<Option<InitialSelection>> for app::InitialSelection {
    fn from(selection: Option<InitialSelection>) -> Self {
        match selection {
            Some(InitialSelection::Latest) => app::InitialSelection::Latest,
            Some(InitialSelection::Head) => app::InitialSelection::Head,
            None => app::InitialSelection::Latest,
        }
    }
}

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let args = Args::parse();
    let (core_config, ui_config, graph_config, color_theme, keybind_patch) = config::load()?;
    let keybind = keybind::KeyBind::new(keybind_patch);

    let image_protocol = args.protocol.or(core_config.option.protocol).into();
    let graph_width = args.graph_width.or(core_config.option.graph_width);
    let graph_style = args.graph_style.or(core_config.option.graph_style).into();
    let graph_antialias = args.resolve_graph_antialias(core_config.option.graph_antialias);
    let simplify_stash = args.resolve_simplify_stashes(core_config.git.simplify_stash);
    let graph_image_width_mode = graph_config.row_image_width;
    let initial_selection = args
        .initial_selection
        .or(core_config.option.initial_selection)
        .into();
    let mailmap = core_config.git.mailmap;
    let primary_branch = args.primary_branch.filter(|s| !s.is_empty());

    let graph_color_set = color::GraphColorSet::new(&graph_config.color);

    let log_opts = git::LogOptions {
        sort: args.order.or(core_config.option.order).into(),
        max_count: args.max_count,
        mailmap,
        simplify_stash,
        ..Default::default()
    };
    let list_opts: git::RevListOptions = args
        .revision_options
        .map(|v| v.into())
        .unwrap_or(git::RevListOptions::all());

    let ctx = Rc::new(app::AppContext {
        repository_path: args.repo,
        keybind,
        core_config,
        ui_config,
        color_theme,
        image_protocol,
    });

    let ec = event::EventController::init();
    let mut refresh_view_context = None;
    let mut terminal = None;

    let ret: Result<()> = (|| loop {
        let repository = git::Repository::load(&ctx.repository_path, &log_opts, &list_opts)?;

        let graph = graph::calc_graph(&repository, primary_branch.as_deref());

        let cell_width_type = check::decide_cell_width_type(&graph, graph_width)?;

        let graph_image_manager = GraphImageManager::new(
            &graph,
            &graph_color_set,
            cell_width_type,
            graph_style,
            graph_antialias,
            graph_image_width_mode,
            image_protocol,
        );

        if terminal.is_none() {
            terminal = Some(ratatui::init());
        }

        let mut app = App::new(
            &repository,
            graph_image_manager,
            &graph_color_set,
            initial_selection,
            ctx.clone(),
            &ec,
        );

        match app.run(terminal.as_mut().unwrap(), refresh_view_context)? {
            Ret::Quit => {
                break Ok(());
            }
            Ret::Refresh(request) => {
                refresh_view_context = Some(request.context);
            }
        }
    })();

    if terminal.is_some() {
        ratatui::restore();
    }
    ret
}
