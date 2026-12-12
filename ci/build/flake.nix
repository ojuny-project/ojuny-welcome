{
  description = "ojuny-welcome build CI target";

  inputs.target.url = "path:../..";
  inputs.nixpkgs.follows = "target/nixpkgs";

  outputs =
    { self, target, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];

      mkFull =
        system:
        let
          pkgs = import nixpkgs { inherit system; };
          lib = pkgs.lib;
          packages = lib.filterAttrs (_: lib.isDerivation) (target.packages.${system} or { });
          nixosOutputs = lib.mapAttrs (_: configuration: configuration.config.system.build.toplevel) (
            lib.filterAttrs (
              _: configuration:
              let
                toplevel = configuration.config.system.build.toplevel or null;
              in
              toplevel != null && toplevel.system == system
            ) (target.nixosConfigurations or { })
          );
          entries =
            lib.mapAttrsToList (name: package: { inherit name; path = package; }) packages
            ++ lib.mapAttrsToList (name: path: {
              name = "system-${name}";
              inherit path;
            }) nixosOutputs;
        in
        pkgs.linkFarm "ojuny-welcome-build-full-${system}" entries;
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
