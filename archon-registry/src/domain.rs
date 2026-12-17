use serde::Deserialize;

#[derive(Clone, Copy, Hash, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Domain {
    VersionControl,
    FileSystem,
    BuildSystem,
    PackageManager,
    TestRunner,
    LinterFormatter,
    Search,
    Network,
    Database,
    Container,
    TaskRunner,
    Documentation,
}

impl Domain {
    pub fn name(&self) -> &'static str {
        match self {
            Domain::VersionControl => "version-control",
            Domain::FileSystem => "file-system",
            Domain::BuildSystem => "build-system",
            Domain::PackageManager => "package-manager",
            Domain::TestRunner => "test-runner",
            Domain::LinterFormatter => "linter-formatter",
            Domain::Search => "search",
            Domain::Network => "network",
            Domain::Database => "database",
            Domain::Container => "container",
            Domain::TaskRunner => "task-runner",
            Domain::Documentation => "documentation",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Domain::VersionControl => {
                "version control tools: commits, branches, diffs, merges, history, and remotes"
            }
            Domain::FileSystem => {
                "file system operations: reading, writing, listing, moving, and deleting files and directories"
            }
            Domain::BuildSystem => {
                "build and compilation tools: compiling sources, linking binaries, and managing build artifacts"
            }
            Domain::PackageManager => {
                "dependency and package management: installing, updating, removing, and resolving packages"
            }
            Domain::TestRunner => {
                "test execution and reporting: running test suites, collecting results, and measuring coverage"
            }
            Domain::LinterFormatter => {
                "linting and code formatting: static analysis, style checks, and automated formatting"
            }
            Domain::Search => {
                "code and content search: grepping, globbing, and structural/AST queries across files"
            }
            Domain::Network => {
                "network and download operations: HTTP requests, fetching remote resources, and downloads"
            }
            Domain::Database => {
                "database and persistence: querying, migrating, and managing local or remote data stores"
            }
            Domain::Container => {
                "container and sandbox runtimes: building, running, and isolating processes in containers"
            }
            Domain::TaskRunner => {
                "task and job orchestration: running scripts, build tasks, watch modes, and scheduled jobs"
            }
            Domain::Documentation => {
                "documentation lookup and retrieval: API docs, man pages, and reference material"
            }
        }
    }

    pub fn from_name(name: &str) -> Option<Domain> {
        match name {
            "version-control" => Some(Domain::VersionControl),
            "file-system" => Some(Domain::FileSystem),
            "build-system" => Some(Domain::BuildSystem),
            "package-manager" => Some(Domain::PackageManager),
            "test-runner" => Some(Domain::TestRunner),
            "linter-formatter" => Some(Domain::LinterFormatter),
            "search" => Some(Domain::Search),
            "network" => Some(Domain::Network),
            "database" => Some(Domain::Database),
            "container" => Some(Domain::Container),
            "task-runner" => Some(Domain::TaskRunner),
            "documentation" => Some(Domain::Documentation),
            _ => None,
        }
    }
}
