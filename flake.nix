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
          pkgs = nixpkgs.legacyPackages.${system};
          gui = pkgs.callPackage ./packaging/nix/gui.nix { src = self; };
          package = pkgs.callPackage ./packaging/nix/package.nix {
            src = self;
            realfilter-gui = gui;
          };
        in
        {
          default = package;
          realfilter = package;
          realfilter-gui = gui;
        }
      );

      overlays.default = final: prev: {
        realfilter-gui = final.callPackage ./packaging/nix/gui.nix { src = self; };
        realfilter = final.callPackage ./packaging/nix/package.nix { src = self; };
      };

      nixosModules.default = import ./packaging/nix/module.nix { inherit self; };
    };
}
