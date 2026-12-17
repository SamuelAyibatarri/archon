use std::{collections::HashMap, error::Error, path::{Path, PathBuf}};

use serde::Deserialize;

mod domain;
pub use domain::Domain;

pub struct Registry {
    generic_tools: HashMap<Domain, Vec<Namespace>>,
    read_tools: ReadToolNamespace,
    write_tools: WriteToolNamespace,
    download_tools: DownloadToolNamespace,
}

impl Registry {
    pub fn list_generic_tools_by_domain(&self, domain_name: String) -> Option<&[Namespace]> {
        let domain = Domain::from_name(&domain_name)?;
        self.generic_tools.get(&domain).map(Vec::as_slice)
    }

    pub fn load_from_aap(path: &Path) -> Result<Self, Box<dyn Error>> {
        let contents = std::fs::read_to_string(path)?;
        let file: AapFile = toml::from_str(&contents)?;
        let mut generic_tools: HashMap<Domain, Vec<Namespace>> = HashMap::new();

        for namespace in file.namespaces {
            generic_tools
                .entry(namespace.domain)
                .or_default()
                .push(namespace);
        }

        Ok(Self {
            generic_tools,
            read_tools: ReadToolNamespace {},
            write_tools: WriteToolNamespace {},
            download_tools: DownloadToolNamespace {},
        })
    }
}

#[derive(Deserialize)]
pub struct Namespace {
    pub name: String,
    pub domain: Domain,
    pub program: PathBuf,
    pub subcommands: Vec<String>,
    pub tools: Vec<GenericTool>,
}

#[derive(Deserialize)]
pub struct GenericTool {
    pub name: String,
    pub description: String,
    pub params: Vec<ParamDef>,
    pub template: Vec<ArgPiece>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ArgPiece {
    Literal { value: String },
    Param { name: String },
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ParamDef {
    Flag { name: String, token: String },
    Choice { name: String, options: Vec<String> },
    Text { name: String },
    Path { name: String },
}

#[derive(Deserialize)]
struct AapFile {
    namespaces: Vec<Namespace>,
}

pub struct ReadToolNamespace {}
pub struct WriteToolNamespace {}
pub struct DownloadToolNamespace {}
