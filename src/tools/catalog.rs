use anyhow::Result;

pub(crate) struct ToolSpec {
    pub name: &'static str,
    pub binary: &'static str,
    pub description: &'static str,
    /// Arguments that make the tool print its version. With none, lum goes by the
    /// version it installed.
    pub version_args: &'static [&'static str],
    pub owner: &'static str,
    pub repo: &'static str,
    /// Release assets per platform. The tool shows up only where it has one.
    pub builds: &'static [Build],
    /// Keep the whole archive in a folder of the tool's own and link the binary from
    /// there, for a tool that needs the files beside it.
    pub keep_folder: bool,
    /// The VS Code extension lum installs along with the tool.
    pub vscode_extension: Option<VsCodeExtension>,
}

/// A VS Code extension that is a folder of the tool's repository and needs no build.
pub(crate) struct VsCodeExtension {
    /// `publisher.name` of its manifest, which VS Code knows it by.
    pub id: &'static str,
    /// Its folder in the repository.
    pub folder: &'static str,
    /// An SVG for VS Code to show, for as long as upstream has no icon of its own.
    pub icon: &'static str,
}

/// One release asset and the platform it runs on.
pub(crate) struct Build {
    /// A `std::env::consts::OS` value.
    pub os: &'static str,
    /// A `std::env::consts::ARCH` value.
    pub arch: &'static str,
    /// The asset's name, with `{version}` standing for the version.
    pub asset: &'static str,
    /// Shown once after installing, for what lum cannot do itself.
    pub note: Option<&'static str>,
}

const CATALOG: &[ToolSpec] = &[ToolSpec {
    name: "blood",
    binary: "blood",
    description: "Blood language compiler",
    // In a project that pins a compiler version, `blood --version` runs that version
    // instead, and downloads it if need be.
    version_args: &[],
    owner: "anomalyco",
    repo: "blood",
    builds: &[
        Build {
            os: "linux",
            arch: "x86_64",
            asset: "blood-{version}-linux-x86_64.tar.gz",
            note: Some(BLOOD_LINUX_NOTE),
        },
        Build {
            os: "linux",
            arch: "aarch64",
            asset: "blood-{version}-linux-arm64.tar.gz",
            note: Some(BLOOD_LINUX_NOTE),
        },
        Build {
            os: "macos",
            arch: "aarch64",
            asset: "blood-{version}-macos-arm64.tar.gz",
            note: None,
        },
    ],
    // blood looks for its standard library, std-store, beside its executable.
    keep_folder: true,
    // Not on the Marketplace, where the Blood extensions are other people's.
    vscode_extension: Some(VsCodeExtension {
        id: "anomalyco.blood",
        folder: "editors/textmate",
        icon: include_str!("blood.svg"),
    }),
}];

/// lld because GNU ld cannot link the debug builds of blood 0.0.19 (anomalyco/blood#59),
/// which `blood run` and `blood test` make unless told otherwise.
const BLOOD_LINUX_NOTE: &str = "Blood compiles your programs with Clang 16 or newer from the system, and `blood run` and `blood test` need lld too; on Arch: sudo pacman -S clang lld";

impl ToolSpec {
    /// The build for this machine, if upstream ships one.
    pub(crate) fn build(&self) -> Option<&'static Build> {
        self.build_for(std::env::consts::OS, std::env::consts::ARCH)
    }

    fn build_for(&self, os: &str, arch: &str) -> Option<&'static Build> {
        self.builds
            .iter()
            .find(|build| build.os == os && build.arch == arch)
    }
}

/// The catalog on this machine: the tools upstream builds for its OS and CPU.
pub(crate) fn tools() -> impl Iterator<Item = &'static ToolSpec> {
    CATALOG.iter().filter(|tool| tool.build().is_some())
}

pub(crate) fn lookup_tool(name: &str) -> Result<&'static ToolSpec> {
    tools()
        .find(|tool| tool.name == name)
        .ok_or_else(|| crate::cli::unknown_name("tool", name, tools().map(|tool| tool.name)))
}

/// The variable that names a local stand-in for a download: `ARTIFACT` for the release asset,
/// `EXTENSION` for the folder of the VS Code extension.
pub(crate) fn test_env(spec: &ToolSpec, download: &str) -> String {
    format!(
        "LUM_TOOLS_TEST_{download}_{}",
        spec.name.replace('-', "_").to_ascii_uppercase()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blood_has_a_build_for_each_platform_upstream_ships() {
        let blood = CATALOG.iter().find(|tool| tool.name == "blood").unwrap();
        let asset = |os, arch| blood.build_for(os, arch).map(|build| build.asset);

        assert_eq!(
            asset("linux", "x86_64"),
            Some("blood-{version}-linux-x86_64.tar.gz")
        );
        assert_eq!(
            asset("linux", "aarch64"),
            Some("blood-{version}-linux-arm64.tar.gz")
        );
        assert_eq!(
            asset("macos", "aarch64"),
            Some("blood-{version}-macos-arm64.tar.gz")
        );
        assert_eq!(asset("macos", "x86_64"), None);
        assert_eq!(asset("windows", "x86_64"), None);
    }
}
