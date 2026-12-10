{
  description = "horizon-rs — typed schema, projection, and CLI for CriomOS cluster horizons.";

  inputs.base.url = "github:LiGoldragon/build-base";

  outputs =
    { self, base }:
    let
      lib = base.inputs.nixpkgs.lib;
      workspace = base.lib.workspaceOutputs {
        cargoNix = ./Cargo.nix;
        memberChecks =
          { check, ... }:
          {
            horizon-lib = check "horizon-lib" [ "default" ];
            horizon-cli = check "horizon-cli" [ "default" ];
          };
        extraChecks =
          { pkgs, toolchain, ... }:
          let
            edition = (builtins.fromTOML (builtins.readFile ./lib/Cargo.toml)).package.edition;
            source =
              files:
              pkgs.lib.fileset.toSource {
                root = ./.;
                fileset = pkgs.lib.fileset.unions files;
              };
            production = source [
              ./lib/src
              ./cli/src
            ];
            law =
              name:
              pkgs.runCommand "horizon-${name}" { src = production; } (
                builtins.readFile (./checks + "/${name}.sh")
              );
            rust = source [
              ./lib/build.rs
              ./lib/src
              ./lib/tests
              ./cli/src
              ./cli/tests
            ];
          in
          {
            no-free-functions = law "no-free-functions";
            no-inherent-methods = law "no-inherent-methods";
            fmt = pkgs.runCommand "horizon-fmt" { nativeBuildInputs = [ toolchain ]; } ''
              rustfmt --check --edition ${edition} ${rust}/lib/build.rs ${rust}/lib/src/lib.rs ${rust}/lib/tests/*.rs ${rust}/cli/src/*.rs ${rust}/cli/tests/*.rs
              touch $out
            '';
          };
      };
    in
    workspace
    // {
      # Lojix composes its Horizon fixture with horizon-compose, and CriomOS
      # runs horizon-cli from the default package: both binaries are the
      # horizon-cli member's.
      packages = lib.mapAttrs (
        system: packages: packages // { horizon-compose = packages.horizon-cli; }
      ) workspace.packages;
      apps = lib.genAttrs base.lib.systems (system: {
        horizon-compose = {
          type = "app";
          program = "${self.packages.${system}.horizon-cli}/bin/horizon-compose";
        };
      });
    };
}
