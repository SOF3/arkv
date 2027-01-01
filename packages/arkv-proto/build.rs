use std::collections::HashMap;
use std::path::PathBuf;
use std::{env, fs, io};

use rootcause::option_ext::OptionExt;
use rootcause::prelude::ResultExt;

fn main() -> rootcause::Result<()> {
    let out_dir =
        PathBuf::from(env::var_os("OUT_DIR").context("build script must have OUT_DIR set")?);

    // cleanup any possible existing files first
    for entry in fs::read_dir(&out_dir).context("list output dir")? {
        let entry = entry.context("list output dir")?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "rs") {
            fs::remove_file(path).context("remove previous generated file")?;
        }
    }

    let proto_dir = PathBuf::from(
        env::var_os("CARGO_MANIFEST_DIR").context("build script must have OUT_DIR set")?,
    )
    .join("../../proto");
    let services_dir = proto_dir.join("services");
    let includes_dir = proto_dir.join("includes");

    let mut services = Vec::new();
    for entry in fs::read_dir(&services_dir).context("list services dir")? {
        let entry = entry.context("list proto dir")?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "proto") {
            println!("cargo::rerun-if-changed={}", path.display());
            services.push(path);
        }
    }

    tonic_prost_build::configure()
        .compile_protos(&services, &[services_dir, includes_dir])
        .context("compile protos")?;

    let mut modules = Vec::new();
    for entry in fs::read_dir(&out_dir).context("list output dir")? {
        let entry = entry.context("list output dir")?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "rs")
            && let Some(stem) = path.file_stem()
            && let Some(stem) = stem.to_str()
            && stem != "index"
        {
            modules.push(stem.to_string());
        }
    }

    let mut index = fs::File::create(out_dir.join("index.rs")).context("create index file")?;
    format_index_modules(&mut index, &modules).context("write index file")?;

    Ok(())
}

fn format_index_modules(index: &mut impl io::Write, modules: &[String]) -> rootcause::Result<()> {
    #[derive(Default)]
    struct Node<'a> {
        children: HashMap<&'a str, Node<'a>>,
        module:   Option<&'a str>,
    }

    impl Node<'_> {
        fn write_index(&self, index: &mut impl io::Write) -> rootcause::Result<()> {
            if let Some(path) = self.module {
                write!(index, "tonic::include_proto!(\"{path}\");")?;
            }
            for (name, child) in &self.children {
                write!(index, "pub mod {name} {{")?;
                child.write_index(index)?;
                write!(index, "}}")?;
            }
            Ok(())
        }
    }

    let mut root = Node::default();

    for module in modules {
        let mut node = &mut root;
        for part in module.split('.') {
            let child = node.children.entry(part).or_default();
            node = child;
        }
        node.module = Some(module);
    }

    root.write_index(index)?;

    Ok(())
}
