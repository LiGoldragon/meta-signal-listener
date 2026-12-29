{
  description = "Generated Listener contracts on the shared build base";
  inputs.base.url = "github:LiGoldragon/build-base";
  outputs = { self, base }: base.lib.workspaceOutputs {
    cargoNix = ./Cargo.nix;
    memberChecks = { check, ... }: { meta-signal-listener = check "meta-signal-listener" [ "datom" ]; };
    extraChecks = { pkgs, toolchain, check, ... }: {
      meta-signal-listener-generated = check "meta-signal-listener" [ "datom" ];
      fmt = pkgs.runCommand "meta-signal-listener-format" { nativeBuildInputs = [ toolchain ]; } ''
        rustfmt --edition 2024 --check ${./src}/lib.rs ${./build.rs}
        touch $out
      '';
    };
  };
}
