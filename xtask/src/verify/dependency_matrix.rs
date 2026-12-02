//! Compares the dependencies each workspace crate declares, as reported by
//! `cargo metadata`, to the allowed matrix in `dependency_matrix/allowed.rs`.

use std::io;
use std::path::Path;

use super::toolchain::{unexpected_metadata as unexpected, workspace_metadata};
use super::{Violation, relative};

mod allowed;

pub fn check(root: &Path) -> io::Result<Vec<Violation>> {
    let metadata = workspace_metadata(root)?;
    let mut violations = Vec::new();
    for package in metadata["packages"].as_array().ok_or_else(unexpected)? {
        let name = package["name"].as_str().ok_or_else(unexpected)?;
        let manifest = relative(
            root,
            Path::new(package["manifest_path"].as_str().ok_or_else(unexpected)?),
        );
        let Some((_, allowed)) = allowed::ALLOWED.iter().find(|(krate, _)| *krate == name) else {
            violations.push(Violation {
                path: manifest,
                message: format!("`{name}` is not in the dependency matrix"),
            });
            continue;
        };
        let mut forbidden = Vec::new();
        for dependency in package["dependencies"].as_array().ok_or_else(unexpected)? {
            let dependency = dependency["name"].as_str().ok_or_else(unexpected)?;
            if !allowed.contains(&dependency) && !forbidden.contains(&dependency) {
                forbidden.push(dependency);
            }
        }
        for dependency in forbidden {
            violations.push(Violation {
                path: manifest.clone(),
                message: format!("`{name}` -> `{dependency}` is not in the dependency matrix"),
            });
        }
    }
    Ok(violations)
}

#[cfg(test)]
mod tests;
