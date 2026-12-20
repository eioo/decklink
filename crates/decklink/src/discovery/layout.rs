//! Lightweight directory inventory and engine evidence.
//!
//! The scanner records names only. This module never opens a data file to
//! inspect engine content, and it never treats a marker as proof that a game
//! launches.

use std::collections::{BTreeMap, BTreeSet};

use super::metadata::ExecutableMetadata;
use super::model::Engine;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DirectoryEntries {
    pub files: BTreeSet<String>,
    pub directories: BTreeSet<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayoutIndex {
    entries: BTreeMap<String, DirectoryEntries>,
}

impl LayoutIndex {
    pub fn record(&mut self, directory: &str, name: &str, is_directory: bool) {
        let entry = self.entries.entry(directory.to_owned()).or_default();
        if is_directory {
            entry.directories.insert(name.to_owned());
        } else {
            entry.files.insert(name.to_owned());
        }
    }

    pub fn directory_count(&self) -> usize {
        self.entries.len()
    }

    pub fn has_file_under(&self, root: &str, names: &[&str]) -> Option<String> {
        let names: Vec<String> = names.iter().map(|name| name.to_ascii_lowercase()).collect();
        for (directory, entries) in self.under(root) {
            for file in &entries.files {
                if names.contains(&file.to_ascii_lowercase()) {
                    return Some(join(directory, file));
                }
            }
        }
        None
    }

    pub fn has_file_suffix_under(&self, root: &str, suffixes: &[&str]) -> Option<String> {
        for (directory, entries) in self.under(root) {
            for file in &entries.files {
                let lower = file.to_ascii_lowercase();
                if suffixes.iter().any(|suffix| lower.ends_with(suffix)) {
                    return Some(join(directory, file));
                }
            }
        }
        None
    }

    pub fn has_directory_under(&self, root: &str, names: &[&str]) -> Option<String> {
        let names: Vec<String> = names.iter().map(|name| name.to_ascii_lowercase()).collect();
        for (directory, entries) in self.under(root) {
            for child in &entries.directories {
                if names.contains(&child.to_ascii_lowercase()) {
                    return Some(join(directory, child));
                }
            }
        }
        None
    }

    pub fn has_directory_suffix_under(&self, root: &str, suffix: &str) -> Option<String> {
        for (directory, entries) in self.under(root) {
            for child in &entries.directories {
                if child.to_ascii_lowercase().ends_with(suffix) {
                    return Some(join(directory, child));
                }
            }
        }
        None
    }

    fn under(&self, root: &str) -> impl Iterator<Item = (&str, &DirectoryEntries)> {
        let root = root.trim_end_matches('/');
        self.entries.iter().filter_map(move |(directory, entries)| {
            (directory == root || directory.starts_with(&format!("{root}/")))
                .then_some((directory.as_str(), entries))
        })
    }
}

fn join(directory: &str, name: &str) -> String {
    if directory.is_empty() {
        name.to_owned()
    } else {
        format!("{directory}/{name}")
    }
}

/// Detects engine evidence from executable paths, bounded metadata and layout
/// names. Returns the strongest engine and human-readable evidence.
pub fn detect_engine(
    layout: &LayoutIndex,
    root: &str,
    paths: &[String],
    metadata: &[&ExecutableMetadata],
) -> (Engine, Vec<String>) {
    let lower_paths: Vec<String> = paths.iter().map(|path| path.to_ascii_lowercase()).collect();
    let mut evidence = Vec::new();

    if lower_paths
        .iter()
        .any(|path| path.contains("unitycrashhandler"))
    {
        evidence.push("Unity crash reporter".to_owned());
        return (Engine::Unity, evidence);
    }
    if let Some(marker) = layout.has_file_under(root, &["UnityPlayer.dll"]) {
        evidence.push(format!("{marker} present"));
        return (Engine::Unity, evidence);
    }
    if layout.has_directory_suffix_under(root, "_data").is_some()
        && layout
            .has_file_under(root, &["globalgamemanagers", "level0"])
            .is_some()
    {
        evidence.push("Unity data directory and globalgamemanagers".to_owned());
        return (Engine::Unity, evidence);
    }
    if metadata
        .iter()
        .any(|metadata| metadata.description_lower().contains("unity technologies"))
    {
        evidence.push("Unity version metadata".to_owned());
        return (Engine::Unity, evidence);
    }

    if lower_paths.iter().any(|path| {
        path.contains("/binaries/win64/")
            || path.contains("/binaries/linux/")
            || path.contains("-win64-shipping")
            || path.contains("/engine/extras/redist/")
    }) {
        evidence.push("Unreal shipping binary layout".to_owned());
        return (Engine::Unreal, evidence);
    }
    if layout.has_directory_under(root, &["Engine"]).is_some()
        && layout.has_directory_under(root, &["Content"]).is_some()
    {
        evidence.push("Unreal Engine and Content directories".to_owned());
        return (Engine::Unreal, evidence);
    }
    if layout.has_file_suffix_under(root, &[".uproject"]).is_some()
        || layout.has_file_suffix_under(root, &[".pak"]).is_some()
    {
        evidence.push("Unreal project or pak marker".to_owned());
        return (Engine::Unreal, evidence);
    }

    if metadata.iter().any(|metadata| metadata.embedded_pck) {
        evidence.push("Embedded Godot PCK marker".to_owned());
        return (Engine::Godot, evidence);
    }
    if layout.has_file_suffix_under(root, &[".pck"]).is_some() {
        evidence.push("Godot PCK file".to_owned());
        return (Engine::Godot, evidence);
    }
    if layout.has_file_under(root, &["project.godot"]).is_some()
        || layout.has_directory_under(root, &["GodotSharp"]).is_some()
    {
        evidence.push("Godot project marker".to_owned());
        return (Engine::Godot, evidence);
    }

    if let Some(marker) = layout.has_file_under(root, &["data.win", "game.unx"]) {
        evidence.push(format!("{marker} present"));
        return (Engine::GameMaker, evidence);
    }

    if let Some(marker) = layout.has_file_under(
        root,
        &["RPG_RT.ini", "Game.rvproj2", "Game.ini", "rgss102e.dll"],
    ) {
        evidence.push(format!("{marker} present"));
        return (Engine::RpgMaker, evidence);
    }
    if layout
        .has_file_suffix_under(root, &[".rxdata", ".rvdata", ".rvdata2"])
        .is_some()
        || layout.has_file_under(root, &["rpg_core.js"]).is_some()
    {
        evidence.push("RPG Maker data marker".to_owned());
        return (Engine::RpgMaker, evidence);
    }

    if lower_paths
        .iter()
        .any(|path| path.contains("/lib/py3-windows-") || path.contains("/lib/py3-linux-"))
    {
        evidence.push("Ren'Py Python runtime".to_owned());
        return (Engine::RenPy, evidence);
    }
    if layout.has_directory_under(root, &["renpy"]).is_some()
        || layout
            .has_file_suffix_under(root, &[".rpyc", ".rpyb"])
            .is_some()
    {
        evidence.push("Ren'Py script marker".to_owned());
        return (Engine::RenPy, evidence);
    }

    if layout
        .has_file_under(root, &["gameinfo.txt", "gameinfo.gi"])
        .is_some()
        || layout.has_file_suffix_under(root, &[".vpk"]).is_some()
        || (layout.has_directory_under(root, &["platform"]).is_some()
            && layout.has_file_under(root, &["engine.dll"]).is_some())
    {
        evidence.push("Source engine layout".to_owned());
        return (Engine::Source, evidence);
    }

    if layout
        .has_file_under(root, &["MonoGame.Framework.dll", "FNA.dll"])
        .is_some()
        || layout.has_file_suffix_under(root, &[".xnb"]).is_some()
    {
        evidence.push("MonoGame/FNA content marker".to_owned());
        return (Engine::MonoGame, evidence);
    }

    if lower_paths.iter().any(|path| path.contains("/jre/bin/")) {
        evidence.push("Bundled Java runtime".to_owned());
        return (Engine::Java, evidence);
    }

    if metadata.iter().any(|metadata| metadata.appimage)
        || lower_paths
            .iter()
            .all(|path| !path.ends_with(".exe") && !path.ends_with(".dll"))
    {
        evidence.push("Native ELF/AppImage executable".to_owned());
        return (Engine::Native, evidence);
    }

    (Engine::Unknown, evidence)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(entries: &[(&str, &str, bool)]) -> LayoutIndex {
        let mut layout = LayoutIndex::default();
        for (directory, name, is_directory) in entries {
            layout.record(directory, name, *is_directory);
        }
        layout
    }

    fn metadata(appimage: bool, embedded_pck: bool) -> ExecutableMetadata {
        ExecutableMetadata {
            appimage,
            embedded_pck,
            ..ExecutableMetadata::default()
        }
    }

    #[test]
    fn detects_unity_from_crash_reporter_or_data_markers() {
        let layout = layout(&[
            ("Game", "Game_Data", true),
            ("Game/Game_Data", "globalgamemanagers", false),
        ]);
        let (engine, evidence) = detect_engine(&layout, "Game", &["Game/Game.exe".to_owned()], &[]);
        assert_eq!(engine, Engine::Unity);
        assert!(!evidence.is_empty());
    }

    #[test]
    fn detects_godot_unreal_gamemaker_and_renpy_markers() {
        let godot = layout(&[("Game", "Game.pck", false)]);
        assert_eq!(
            detect_engine(&godot, "Game", &["Game/Game".to_owned()], &[]).0,
            Engine::Godot
        );

        let unreal = layout(&[("Game", "Engine", true), ("Game", "Content", true)]);
        assert_eq!(
            detect_engine(&unreal, "Game", &["Game/Game.exe".to_owned()], &[]).0,
            Engine::Unreal
        );

        let gamemaker = layout(&[("Game", "data.win", false)]);
        assert_eq!(
            detect_engine(&gamemaker, "Game", &["Game/Game.exe".to_owned()], &[]).0,
            Engine::GameMaker
        );

        let renpy = layout(&[("Game", "renpy", true)]);
        assert_eq!(
            detect_engine(&renpy, "Game", &["Game/Game.exe".to_owned()], &[]).0,
            Engine::RenPy
        );
    }

    #[test]
    fn detects_appimage_and_native_elf() {
        let metadata = [metadata(true, false)];
        let refs: Vec<&ExecutableMetadata> = metadata.iter().collect();
        assert_eq!(
            detect_engine(
                &LayoutIndex::default(),
                "Game",
                &["Game/Game.AppImage".to_owned()],
                &refs
            )
            .0,
            Engine::Native
        );
        assert_eq!(
            detect_engine(
                &LayoutIndex::default(),
                "Game",
                &["Game/Game".to_owned()],
                &[]
            )
            .0,
            Engine::Native
        );
    }

    #[test]
    fn ignores_markers_outside_the_installation_root() {
        let layout = layout(&[("Other", "UnityPlayer.dll", false)]);
        let (engine, _) = detect_engine(&layout, "Game", &["Game/Game.exe".to_owned()], &[]);
        assert_eq!(engine, Engine::Unknown);
    }
}
