{
  description = "Extensible AST traversal tool for building a cross-language dependency graph";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = {
    nixpkgs,
    fenix,
    ...
  }: let
    systems = [
      "x86_64-linux"
      "aarch64-linux"
      "aarch64-darwin"
    ];
    index = {
      scripts = {
        e2e = ./e2e/main.nix;
        write-direnv-script-bins = ./scripts/write-direnv-script-bins/main.nix;
      };
    };

    forAllSystems = f:
      nixpkgs.lib.genAttrs systems (
        system: let
          pkgs = nixpkgs.legacyPackages.${system};
          toolchainFor = fenixPkgs:
            fenixPkgs.stable.withComponents [
              "cargo"
              "clippy"
              "rust-src"
              "rustc"
              "rustfmt"
              "rust-analyzer"
            ];
          toolchain = toolchainFor fenixPkgs;
          rustPlatform = pkgs.makeRustPlatform {
            cargo = toolchain;
            rustc = toolchain;
          };

          fenixPkgs = fenix.packages.${system};
          reach = rustPlatform.buildRustPackage {
            pname = "reach";
            version = (fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version;
            src = ./.;
            cargoLock.lockFile = ./Cargo.lock;
            cargoBuildFlags = [
              "--package"
              "reach"
            ];
            meta = {
              description = "Extensible AST traversal tool for building a cross-language dependency graph";
              license = pkgs.lib.licenses.gpl3Plus;
              mainProgram = "reach";
            };
          };

          deps = {inherit pkgs reach toolchain;};
        in
          f (deps
            // {
              scripts = builtins.mapAttrs (_: path: import path deps) index.scripts;
            })
      );
  in {
    packages = forAllSystems (
      {reach, ...}: {
        inherit reach;
        default = reach;
      }
    );

    legacyPackages = forAllSystems ({scripts, ...}: {inherit scripts;});

    devShells = forAllSystems (
      {
        pkgs,
        toolchain,
        ...
      }: {
        default = pkgs.mkShell {
          packages = [
            toolchain
            pkgs.cargo-nextest
          ];
        };
      }
    );

    inherit index;

    formatter = forAllSystems ({pkgs, ...}: pkgs.alejandra);
  };
}
