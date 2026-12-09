use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub fn write(inputs: &Path, out: &Path) -> io::Result<Vec<PathBuf>> {
    let catalog = super::models::Catalog::load(inputs)?;
    fn collect(directory: &Path, directories: &mut Vec<PathBuf>) -> io::Result<()> {
        directories.push(directory.to_owned());
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                collect(&path, directories)?;
            }
        }
        Ok(())
    }
    let root = inputs.join("peripherals");
    let mut names = catalog
        .entries
        .values()
        .filter(|entry| entry.source.is_some())
        .map(|entry| entry.driver.clone())
        .collect::<Vec<_>>();
    let mut directories = Vec::new();
    collect(&root, &mut directories)?;
    names.sort();
    names.dedup();
    directories.sort();
    directories.push(root.join("models.json"));
    let values = names
        .iter()
        .map(|name| format!("{name:?}"))
        .collect::<Vec<_>>()
        .join(",");
    let metadata = inputs.join("metadata");
    let instances = instance_names(&metadata)?
        .iter()
        .map(|name| format!("{name:?}"))
        .collect::<Vec<_>>()
        .join(",");
    directories.push(metadata);
    fs::create_dir_all(out)?;
    fs::write(
        out.join("meta_peripherals.rs"),
        format!(
            "/// List of all nxp-pac peripherals, whether they are used or not.\npub const META_PERIPHERALS: &[&str] = &[{values}];\n\
             /// Names of all peripheral instances across every chip, whether they are used or not.\npub const META_PERIPHERAL_NAMES: &[&str] = &[{instances}];\n"
        ),
    )?;
    Ok(directories)
}

/// Collects `peripherals[].name` from every chip metadata file, sorted and deduplicated.
fn instance_names(metadata: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(metadata)? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "json") || path.file_name().is_some_and(|f| f == "schema.json") {
            continue;
        }
        let json: serde_json::Value = serde_json::from_slice(&fs::read(&path)?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("{}: {e}", path.display())))?;
        if let Some(peripherals) = json.get("peripherals").and_then(|p| p.as_array()) {
            names.extend(
                peripherals
                    .iter()
                    .filter_map(|p| p.get("name").and_then(|n| n.as_str()))
                    .map(str::to_owned),
            );
        }
    }
    names.sort();
    names.dedup();
    Ok(names)
}
