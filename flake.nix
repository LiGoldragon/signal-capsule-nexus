{
  description = "signal-capsule-nexus — generated ordinary capsule-nexus Signal contract";

  inputs = {
    base.url = "github:LiGoldragon/build-base";
    logos-zero = {
      url = "github:LiGoldragon/logos-zero/750804a0b434367d558c5fd5ab0a198effc6ccd2";
      inputs.base.follows = "base";
    };
  };

  # Cargo.nix is generated from Cargo.lock by the build base's crate2nix and
  # committed, so evaluation imports no derivation:
  #   nix shell github:LiGoldragon/build-base#toolchain github:LiGoldragon/build-base#crate2nix -c crate2nix generate
  outputs =
    { self, base, logos-zero }:
    base.lib.workspaceOutputs {
      cargoNix = ./Cargo.nix;

      # Every test runs with every feature on.
      memberChecks = { check, ... }: { signal-capsule-nexus = check "signal-capsule-nexus" [ "default" "datom" ]; };

      extraChecks =
        { pkgs, toolchain, check, doc, ... }:
        let
          manifest = builtins.fromTOML (builtins.readFile ./Cargo.toml);
          rust = pkgs.lib.fileset.toSource {
            root = ./.;
            fileset = pkgs.lib.fileset.unions [ ./src ./tests ];
          };
        in
        {
          generated = pkgs.runCommand "signal-capsule-nexus-generated" {
            generator = logos-zero.packages.${pkgs.stdenv.hostPlatform.system}.default;
            declaration = ./signal.logos;
            committed = ./src/generated.rs;
            XDG_CONFIG_HOME = ./checks/configuration;
          } ''
            temporary="$(mktemp -d)"
            "$generator/bin/logos-zero" "Generate.{ [ $declaration ] $temporary }" | grep -q '^Generated'
            cmp "$temporary/$(basename "$declaration" .logos).rs" "$committed"
            touch "$out"
          '';
          # The tests under the default feature set alone.
          test-default = check "signal-capsule-nexus" [ "default" ];
          fmt = pkgs.runCommand "signal-capsule-nexus-fmt" { nativeBuildInputs = [ toolchain ]; } ''
            rustfmt --check --edition ${manifest.package.edition} ${rust}/src/lib.rs ${rust}/tests/*.rs
            touch $out
          '';
          doc = doc "signal-capsule-nexus" [ "default" "datom" ] [ "-D" "warnings" ];
        };
    };
}
