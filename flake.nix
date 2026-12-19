{
  description = "RealFilter microphone effects for PipeWire";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in
    {
      packages = forAllSystems (
        system:
        let
          package = nixpkgs.legacyPackages.${system}.callPackage ./packaging/nix/package.nix {
            src = self;
          };
        in
        {
          default = package;
          realfilter = package;
        }
      );

      overlays.default = final: prev: {
        realfilter = final.callPackage ./packaging/nix/package.nix {
          src = self;
        };
      };

      nixosModules.default = import ./packaging/nix/module.nix { inherit self; };
    };
}
