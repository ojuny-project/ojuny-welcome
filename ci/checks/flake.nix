{
  description = "ojuny-welcome checks CI target";

  inputs.target.url = "path:../..";
  inputs.nixpkgs.follows = "target/nixpkgs";

  outputs =
    { self, target, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];

      binaryInfo = builtins.fromJSON (builtins.readFile ../../binary-url.json);

      mkFull =
        system:
        let
          pkgs = import nixpkgs { inherit system; };
          lib = pkgs.lib;
          package = target.packages.${system}.default;
          checks = (target.checks.${system} or { }) // import ../../tests/light-nix.nix {
            inherit
              pkgs
              lib
              nixpkgs
              system
              package
              binaryInfo
              ;
            self = target;
            src = package.src;
          };
        in
        pkgs.linkFarm "ojuny-welcome-checks-full-${system}" (
          lib.mapAttrsToList (name: check: { inherit name; path = check; }) checks
        );
    in
    {
      hydraJobs = builtins.listToAttrs (
        map (system: {
          name = system;
          value = { full = mkFull system; };
        }) systems
      );
    };
}
