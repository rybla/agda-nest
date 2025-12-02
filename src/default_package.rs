use anyhow::Result;
use std::fs;

pub fn init_package(name: &str) -> Result<()> {
    // -------------------------------------------------------------------------

    fs::write(
        "flake.nix",
        format!(
            "
{{
    description = \"TODO: description of package ${name}.\";

    inputs = {{
        nixpkgs.url = \"github:NixOS/nixpkgs/nixos-unstable\";
        flake-utils.url = \"github:numtide/flake-utils\";
    }};

    outputs = {{ self, nixpkgs, flake-utils }}:
    flake-utils.lib.eachDefaultSystem (system:
    let
        pkgs = nixpkgs.legacyPackages.${{system}};

        agdaWithPkgs = pkgs.agda.withPackages (p: [
            p.standard-library
        ]);
    in
        {{
            devShells.default = pkgs.mkShell {{
                buildInputs = [
                    agdaWithPkgs
                ];
            }};
        }}
    );
}}
"
        )
        .trim_start(),
    )?;

    // -------------------------------------------------------------------------

    fs::write(
        "nest.nix",
        format!(
            "
{{ agdaPackages }}: with agdaPackages; rec {{

    {name} = mkDerivation {{
        pname = \"{name}\";
        version = \"0.1\";
        src = ./src;
        meta = {{ }};
        libraryFile = \"{name}.agda-lib\";
        buildInputs = [
            standard-library
            standard-library-classes
            standard-library-meta
        ];
    }};

    default = {name};
}}
        "
        )
        .trim_start(),
    )?;

    // -------------------------------------------------------------------------

    fs::write(
        format!("{name}.agda-lib"),
        format!(
            "
name: ${name}
include: src
depend:
    standard-library
    standard-library-classes
    standard-library-meta
flags:
"
        )
        .trim_start(),
    )?;

    // -------------------------------------------------------------------------

    fs::write(
        ".gitignore",
        "
build
.agdai
"
        .trim_start(),
    )?;

    // -------------------------------------------------------------------------

    fs::create_dir("src/")?;

    fs::write(
        "src/Everything.agda",
        "
module Everything where
"
        .trim_start(),
    )?;

    Ok(())
}
