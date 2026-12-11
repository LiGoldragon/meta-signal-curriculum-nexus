{
  description = "Curriculum Meta Signal: the owner's settings for the Curriculum Nexus.";

  inputs.base.url = "github:LiGoldragon/build-base";

  outputs = { self, base }: base.lib.workspaceOutputs {
    cargoNix = ./Cargo.nix;
    memberChecks = { check, ... }: {
      meta-signal-curriculum-nexus = check "meta-signal-curriculum-nexus" [ "default" "datom" "translating" ];
    };
  };
}
