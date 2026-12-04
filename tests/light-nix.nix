{
  self,
  pkgs,
  lib,
  nixpkgs,
  system,
  package,
  src,
  binaryInfo,
}:
let
  inherit (builtins) attrNames;

  checkName = id: "check-" + lib.replaceStrings [ "." ] [ "-" ] id;

  mkCheck =
    id: cond:
    if cond then
      pkgs.runCommand (checkName id) { } ''
        touch $out
      ''
    else
      throw "inventory check ${id} failed";

  runCheck =
    id: script:
    pkgs.runCommand (checkName id) {
      nativeBuildInputs = with pkgs; [
        bash
        coreutils
        findutils
        gnugrep
        gnused
      ];
    } script;

  flakeSource = builtins.readFile ../flake.nix;
  binarySource = builtins.readFile ../nix/binary.nix;
  moduleSource = builtins.readFile ../modules/nixos.nix;

  names = drvs: map (drv: drv.name or "") drvs;
  provides =
    needles: drvs: lib.all (needle: lib.any (name: lib.hasPrefix needle name) (names drvs)) needles;

  onX86 = system == "x86_64-linux";

  testPackage = package.overrideAttrs (_: {
    doCheck = false;
  });

  nixosSystemFor =
    modules:
    nixpkgs.lib.nixosSystem {
      inherit system;
      modules = [
        self.nixosModules.default
        { system.stateVersion = "24.11"; }
      ]
      ++ modules;
    };
  nixosOptions = (nixosSystemFor [ ]).options;
  nixosOptionsWithoutModule =
    (nixpkgs.lib.nixosSystem {
      inherit system;
      modules = [ { system.stateVersion = "24.11"; } ];
    }).options;
  configFor = modules: (nixosSystemFor modules).config;
  rejects = thunk: !(builtins.tryEval (builtins.deepSeq thunk true)).success;

  latestRelease = binaryInfo.releases.${binaryInfo.latest};
  latestPackage = latestRelease.packages.ojuny-welcome;

  baseDirs = ''
    mkdir -p dat/nix/store
    printf 'app /nix/store/bbbbbbbb-app/bin/app\n' > dat/nix/store/aaaaaaaa-startup
    mkdir -p dat/nix/store/bbbbbbbb-app/share
    echo fixture > dat/nix/store/bbbbbbbb-app/share/fixture.txt
  '';

  noShareDirs = ''
    mkdir -p dat/nix/store
    printf 'app /nix/store/bbbbbbbb-app/bin/app\n' > dat/nix/store/aaaaaaaa-startup
  '';

  twoStartupDirs = ''
    mkdir -p dat/nix/store
    printf 'app /nix/store/bbbbbbbb-app/bin/app\n' > dat/nix/store/aaaaaaaa-startup
    printf 'app /nix/store/cccccccc-app/bin/app\n' > dat/nix/store/zzzzzzzz-startup
    mkdir -p dat/nix/store/bbbbbbbb-app/share dat/nix/store/cccccccc-app/share
    echo first > dat/nix/store/bbbbbbbb-app/share/fixture.txt
    echo second > dat/nix/store/cccccccc-app/share/fixture.txt
  '';

  mkAsset =
    name: dirs:
    pkgs.runCommand name { } ''
          cat > $out <<'SCRIPT'
      #!/bin/sh
      set -eu
      ${dirs}
      SCRIPT
          chmod +x $out
    '';

  baseAsset = mkAsset "fixture-asset" baseDirs;
  noShareAsset = mkAsset "fixture-asset-no-share" noShareDirs;
  twoAsset = mkAsset "fixture-asset-two-startup" twoStartupDirs;

  fixtureArgs = {
    name = "fixture-pkg";
    program = "fixture-program";
    file = "fixture.bin";
    info = {
      repo = "fixture/repo";
      inherit system;
      tag = "v0.0.0";
      version = "0.0.0";
      url = "https://example.invalid/fixture.bin";
      hash = "sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
    };
    postInstall = "";
    fetchurl = _: baseAsset;
  };

  mkFixture = extra: pkgs.callPackage ../nix/binary.nix (fixtureArgs // extra);

  fixtureBinary = mkFixture { };
  fixtureNoShare = mkFixture { fetchurl = _: noShareAsset; };
  fixtureTwoStartup = mkFixture { fetchurl = _: twoAsset; };
  fixtureCustomNames = mkFixture {
    name = "pkg-name";
    program = "prog-name";
  };
  fixturePostInstall = mkFixture {
    postInstall = ''
      test -f "$out/bin/fixture-program"
      touch "$out/postinstall-ran"
    '';
  };

  mismatchSystem = if system == "x86_64-linux" then "aarch64-linux" else "x86_64-linux";
  mismatchBinary = mkFixture {
    info = fixtureArgs.info // {
      system = mismatchSystem;
    };
  };

  binaryPackage = if onX86 then self.packages.${system}.ojuny-welcome-binary else null;

  moduleConfigDefault = configFor [ ];
  moduleConfigNamed =
    (nixpkgs.lib.nixosSystem {
      inherit system;
      modules = [
        self.nixosModules.ojuny-welcome
        { system.stateVersion = "24.11"; }
      ];
    }).config;
in
{
  # ---------------------------------------------------------------- flake.1
  # INVENTORY: flake.1.1
  inventory-flake-1-1 = runCheck "flake.1.1" ''
    test -x ${testPackage}/bin/ojuny-welcome
    touch $out
  '';

  # INVENTORY: flake.1.2
  inventory-flake-1-2 = mkCheck "flake.1.2" (
    self.packages.${system}.default.drvPath == self.packages.${system}.package.drvPath
  );

  # INVENTORY: flake.1.16
  inventory-flake-1-16 = mkCheck "flake.1.16" (
    package.meta.mainProgram == "ojuny-welcome"
    && package.meta.license.shortName == "gpl3Plus"
    && lib.all (platform: lib.hasSuffix "-linux" platform) package.meta.platforms
    && lib.elem "x86_64-linux" package.meta.platforms
  );

  # INVENTORY: flake.1.18
  inventory-flake-1-18 = mkCheck "flake.1.18" (
    lib.hasInfix "rustPlatform.buildRustPackage" flakeSource
    && lib.hasInfix "doCheck = true" flakeSource
    && lib.hasInfix "src/main.rs" (builtins.readFile ../Cargo.toml)
  );

  # ---------------------------------------------------------------- flake.2
  # INVENTORY: flake.2.1
  inventory-flake-2-1 = mkCheck "flake.2.1" (
    !onX86 || (self.packages.${system} ? ojuny-welcome-binary)
  );

  # INVENTORY: flake.2.2
  inventory-flake-2-2 = mkCheck "flake.2.2" (!(self.packages.aarch64-linux ? ojuny-welcome-binary));

  # INVENTORY: flake.2.3
  inventory-flake-2-3 = mkCheck "flake.2.3" (
    lib.hasInfix "builtins.pathExists ./binary-url.json" flakeSource
    && lib.hasInfix "else" flakeSource
    && lib.hasInfix "binaryInfo == null" flakeSource
  );

  # INVENTORY: flake.2.4
  inventory-flake-2-4 = mkCheck "flake.2.4" (lib.hasInfix "binaryInfo.latest != \"\"" flakeSource);

  # INVENTORY: flake.2.5
  inventory-flake-2-5 = mkCheck "flake.2.5" (lib.hasInfix "binaryInfo.system == system" flakeSource);

  # INVENTORY: flake.2.6
  inventory-flake-2-6 = mkCheck "flake.2.6" (
    !onX86
    || (binaryPackage != null && binaryPackage.drvPath != "" && lib.hasInfix "chmod 755" binarySource)
  );

  # INVENTORY: flake.2.7
  inventory-flake-2-7 = mkCheck "flake.2.7" (
    !onX86 || (binaryPackage.pname == "ojuny-welcome" && binaryPackage.version == latestRelease.version)
  );

  # INVENTORY: flake.2.8
  inventory-flake-2-8 = mkCheck "flake.2.8" (
    (self.packages.x86_64-linux ? ojuny-welcome-binary)
    && !(self.packages.aarch64-linux ? ojuny-welcome-binary)
  );

  # INVENTORY: flake.2.9
  inventory-flake-2-9 = mkCheck "flake.2.9" (
    !onX86 || binaryPackage.version == latestRelease.version
  );

  # ---------------------------------------------------------------- flake.3
  # INVENTORY: flake.3.1
  inventory-flake-3-1 = mkCheck "flake.3.1" (self.apps.${system}.default.type == "app");

  # INVENTORY: flake.3.2
  inventory-flake-3-2 = mkCheck "flake.3.2" (
    self.apps.${system}.default.program == "${package}/bin/ojuny-welcome"
  );

  # INVENTORY: flake.3.3
  inventory-flake-3-3 = runCheck "flake.3.3" ''
    test -x ${testPackage}/bin/ojuny-welcome
    touch $out
  '';

  # INVENTORY: flake.3.4
  inventory-flake-3-4 = mkCheck "flake.3.4" (
    lib.hasPrefix "${package}" self.apps.${system}.default.program
  );

  # INVENTORY: flake.3.5
  inventory-flake-3-5 = mkCheck "flake.3.5" (
    self.apps.x86_64-linux ? default && self.apps.aarch64-linux ? default
  );

  # INVENTORY: flake.3.6
  inventory-flake-3-6 = mkCheck "flake.3.6" (
    lib.hasSuffix "/bin/ojuny-welcome" self.apps.${system}.default.program
  );

  # ---------------------------------------------------------------- flake.4
  # INVENTORY: flake.4.1
  inventory-flake-4-1 = mkCheck "flake.4.1" (
    self.apps.${system}.ci.type == "app" && lib.hasSuffix "/bin/ci" self.apps.${system}.ci.program
  );

  # INVENTORY: flake.4.2
  inventory-flake-4-2 = runCheck "flake.4.2" ''
    grep -Fq 'exec nix flake check' ${self.apps.${system}.ci.program}
    touch $out
  '';

  # INVENTORY: flake.4.4
  inventory-flake-4-4 = runCheck "flake.4.4" ''
    grep -Fq 'exec nix flake check "$@"' ${self.apps.${system}.ci.program}
    touch $out
  '';

  # INVENTORY: flake.4.6
  inventory-flake-4-6 = mkCheck "flake.4.6" (
    self.apps.x86_64-linux ? ci && self.apps.aarch64-linux ? ci
  );

  # ---------------------------------------------------------------- flake.5
  # INVENTORY: flake.5.2
  inventory-flake-5-2 = mkCheck "flake.5.2" (
    self.checks.${system}.default.name == "check-ojuny-welcome"
  );

  # INVENTORY: flake.5.3
  inventory-flake-5-3 = mkCheck "flake.5.3" (lib.hasInfix "echo \${package} >/dev/null" flakeSource);

  # INVENTORY: flake.5.6
  inventory-flake-5-6 = mkCheck "flake.5.6" (
    self.checks.x86_64-linux ? default && self.checks.aarch64-linux ? default
  );

  # ---------------------------------------------------------------- flake.6
  # INVENTORY: flake.6.1
  inventory-flake-6-1 = mkCheck "flake.6.1" (
    provides [
      "cargo"
      "rustc"
      "rustfmt"
      "clippy"
      "rust-analyzer"
      "pkg-config"
    ] self.devShells.${system}.default.nativeBuildInputs
  );

  # INVENTORY: flake.6.2
  inventory-flake-6-2 = mkCheck "flake.6.2" (
    provides [
      "gtk4"
      "libadwaita"
      "glib"
      "wlr-randr"
      "nixfmt"
    ] self.devShells.${system}.default.buildInputs
  );

  # INVENTORY: flake.6.3
  inventory-flake-6-3 = mkCheck "flake.6.3" (
    self.devShells.${system}.default.TINTED_SCHEMES_DIR == package.TINTED_SCHEMES_DIR
    && package.TINTED_SCHEMES_DIR != ""
  );

  # INVENTORY: flake.6.6
  inventory-flake-6-6 = mkCheck "flake.6.6" (
    let
      shell = self.devShells.${system}.default;
    in
    !(lib.any (drv: lib.hasPrefix "ojuny-welcome" (drv.name or "")) shell.nativeBuildInputs)
    && !(lib.any (drv: lib.hasPrefix "ojuny-welcome" (drv.name or "")) shell.buildInputs)
  );

  # ---------------------------------------------------------------- flake.7
  # INVENTORY: flake.7.1
  inventory-flake-7-1 = mkCheck "flake.7.1" (
    builtins.attrNames self.hydraJobs == [ "x86_64-linux" ]
    &&
      builtins.attrNames self.hydraJobs.x86_64-linux == [
        "checks"
        "full"
      ]
    &&
      builtins.attrNames self.hydraJobs.x86_64-linux.checks == builtins.attrNames self.checks.x86_64-linux
  );

  # INVENTORY: flake.7.2
  inventory-flake-7-2 = mkCheck "flake.7.2" (self.hydraJobs.x86_64-linux.full.drvPath != "");

  # INVENTORY: flake.7.3
  inventory-flake-7-3 = mkCheck "flake.7.3" (self.checks.aarch64-linux.default.drvPath != "");

  # INVENTORY: flake.7.4
  inventory-flake-7-4 = mkCheck "flake.7.4" (builtins.attrNames self.hydraJobs == [ "x86_64-linux" ]);

  # INVENTORY: flake.7.5
  inventory-flake-7-5 = mkCheck "flake.7.5" (
    self.hydraJobs.x86_64-linux.checks.default.drvPath == self.checks.x86_64-linux.default.drvPath
  );

  # ---------------------------------------------------------------- flake.8
  # INVENTORY: flake.8.1
  inventory-flake-8-1 = mkCheck "flake.8.1" (
    (self.lib.mkBinary { inherit system; }).drvPath != ""
    && (self.lib.mkBinary { inherit system; }).version == latestRelease.version
  );

  # INVENTORY: flake.8.2
  inventory-flake-8-2 = mkCheck "flake.8.2" (
    (self.lib.mkBinary {
      inherit system;
      tag = "v0.1.0";
    }).version == "0.1.0"
    &&
      lib.hasInfix "v0.1.0"
        (self.lib.mkBinary {
          inherit system;
          tag = "v0.1.0";
        }).meta.description
  );

  # INVENTORY: flake.8.3
  inventory-flake-8-3 = mkCheck "flake.8.3" (
    (self.lib.mkBinary {
      inherit system;
      package = "ojuny-welcome";
    }).pname == "ojuny-welcome"
  );

  # INVENTORY: flake.8.4
  inventory-flake-8-4 = mkCheck "flake.8.4" (
    !(latestPackage ? program)
    && (self.lib.mkBinary { inherit system; }).meta.mainProgram == "ojuny-welcome"
  );

  # INVENTORY: flake.8.5
  inventory-flake-8-5 = mkCheck "flake.8.5" (
    lib.hasInfix "packageInfo.program or package" flakeSource
  );

  # INVENTORY: flake.8.6
  inventory-flake-8-6 = mkCheck "flake.8.6" (
    lib.hasInfix "org.ojuny.Welcome.desktop" flakeSource
    && lib.hasInfix "\"$out/share/applications/org.ojuny.Welcome.desktop\"" flakeSource
    && lib.hasInfix "postInstall" binarySource
    && builtins.pathExists ../org.ojuny.Welcome.desktop
  );

  # INVENTORY: flake.8.7
  inventory-flake-8-7 = mkCheck "flake.8.7" (
    !onX86
    ||
      binaryPackage.src.drvPath == (pkgs.fetchurl {
        inherit (latestPackage) url hash;
        name = latestPackage.file;
      }).drvPath
  );

  # INVENTORY: flake.8.8
  inventory-flake-8-8 = mkCheck "flake.8.8" (
    !onX86
    || (
      binaryPackage.meta.description == "${binaryInfo.repo} pre-built Linux binary (${latestRelease.tag})"
      && binaryPackage.meta.homepage == "https://github.com/${binaryInfo.repo}"
      && binaryPackage.version == latestRelease.version
      && binaryPackage.meta.platforms == [ system ]
    )
  );

  # INVENTORY: flake.8.9
  inventory-flake-8-9 = mkCheck "flake.8.9" (
    (self.lib.mkBinary { system = "x86_64-linux"; }).drvPath != ""
  );

  # ---------------------------------------------------------------- flake.9
  # INVENTORY: flake.9.1
  inventory-flake-9-1 = mkCheck "flake.9.1" (
    moduleConfigDefault.services.ojuny-welcome.enable == moduleConfigNamed.services.ojuny-welcome.enable
    &&
      moduleConfigDefault.services.ojuny-welcome.package.drvPath
      == moduleConfigNamed.services.ojuny-welcome.package.drvPath
  );

  # INVENTORY: flake.9.2
  inventory-flake-9-2 = mkCheck "flake.9.2" (
    nixosOptions.services.ojuny-welcome ? enable && nixosOptions.services.ojuny-welcome ? package
  );

  # INVENTORY: flake.9.3
  inventory-flake-9-3 = mkCheck "flake.9.3" (
    builtins.isFunction self.nixosModules.default && builtins.isFunction self.nixosModules.ojuny-welcome
  );

  # INVENTORY: flake.9.4
  inventory-flake-9-4 = mkCheck "flake.9.4" (
    moduleConfigDefault.services.ojuny-welcome.enable == moduleConfigNamed.services.ojuny-welcome.enable
    &&
      moduleConfigDefault.services.ojuny-welcome.package.drvPath
      == moduleConfigNamed.services.ojuny-welcome.package.drvPath
    &&
      (moduleConfigDefault.environment.etc ? "xdg/autostart/ojuny-welcome.desktop")
      == (moduleConfigNamed.environment.etc ? "xdg/autostart/ojuny-welcome.desktop")
  );

  # INVENTORY: flake.9.5
  inventory-flake-9-5 = mkCheck "flake.9.5" (
    nixosOptions.services.ojuny-welcome.package.default.drvPath
    == self.packages.${system}.default.drvPath
  );

  # INVENTORY: flake.9.6
  inventory-flake-9-6 = mkCheck "flake.9.6" (
    builtins.attrNames nixosOptions.services.ojuny-welcome == [
      "enable"
      "package"
    ]
  );

  # --------------------------------------------------------------- flake.10
  # INVENTORY: flake.10.1
  inventory-flake-10-1 = mkCheck "flake.10.1" (
    lib.hasInfix "if binaryInfo == null then" flakeSource
    && lib.hasInfix "throw \"ojuny-welcome: binary-url.json is missing\"" flakeSource
  );

  # INVENTORY: flake.10.2
  inventory-flake-10-2 = mkCheck "flake.10.2" (
    lib.hasInfix "binaryInfo.releases.\${tag}" flakeSource
    && lib.hasInfix "throw \"ojuny-welcome: binary-url.json is missing\"" flakeSource
  );

  # INVENTORY: flake.10.3
  inventory-flake-10-3 = mkCheck "flake.10.3" (
    rejects
      (self.lib.mkBinary {
        inherit system;
        tag = "v9.9.9";
      }).drvPath
    && lib.hasInfix "release '\${tag}' is not recorded in binary-url.json" flakeSource
  );

  # INVENTORY: flake.10.4
  inventory-flake-10-4 = mkCheck "flake.10.4" (
    rejects
      (self.lib.mkBinary {
        inherit system;
        package = "nope";
      }).drvPath
    && lib.hasInfix "package '\${package}' is not recorded in release '\${tag}'" flakeSource
  );

  # INVENTORY: flake.10.5
  inventory-flake-10-5 = mkCheck "flake.10.5" (
    lib.hasInfix "release '\${tag}' is not recorded in binary-url.json" flakeSource
  );

  # INVENTORY: flake.10.6
  inventory-flake-10-6 = mkCheck "flake.10.6" (
    lib.hasInfix "package '\${package}' is not recorded in release '\${tag}'" flakeSource
  );

  # INVENTORY: flake.10.7
  inventory-flake-10-7 = mkCheck "flake.10.7" (
    rejects
      (self.lib.mkBinary {
        inherit system;
        package = "nope";
      }).drvPath
  );

  # INVENTORY: flake.10.8
  inventory-flake-10-8 = mkCheck "flake.10.8" (
    lib.hasInfix "release.packages.\${package}" flakeSource
    && lib.hasInfix "release.packages.\${package}" flakeSource
  );

  # --------------------------------------------------------------- flake.11
  # INVENTORY: flake.11.1
  inventory-flake-11-1 = mkCheck "flake.11.1" (
    self.packages.x86_64-linux ? default
    && self.apps.x86_64-linux ? default
    && self.checks.x86_64-linux ? default
    && self.devShells.x86_64-linux ? default
  );

  # INVENTORY: flake.11.2
  inventory-flake-11-2 = mkCheck "flake.11.2" (
    self.packages.aarch64-linux ? default
    && self.apps.aarch64-linux ? default
    && self.checks.aarch64-linux ? default
    && self.devShells.aarch64-linux ? default
  );

  # INVENTORY: flake.11.3
  inventory-flake-11-3 = mkCheck "flake.11.3" (
    builtins.attrNames self.packages == [
      "aarch64-linux"
      "x86_64-linux"
    ]
    &&
      builtins.attrNames self.apps == [
        "aarch64-linux"
        "x86_64-linux"
      ]
    &&
      builtins.attrNames self.checks == [
        "aarch64-linux"
        "x86_64-linux"
      ]
    &&
      builtins.attrNames self.devShells == [
        "aarch64-linux"
        "x86_64-linux"
      ]
  );

  # INVENTORY: flake.11.4
  inventory-flake-11-4 = mkCheck "flake.11.4" (self.packages.aarch64-linux.default.drvPath != "");

  # INVENTORY: flake.11.5
  inventory-flake-11-5 = mkCheck "flake.11.5" (
    self.apps.x86_64-linux ? ci
    && self.apps.aarch64-linux ? ci
    && self.checks.x86_64-linux ? default
    && self.checks.aarch64-linux ? default
  );

  # INVENTORY: flake.11.6
  inventory-flake-11-6 = mkCheck "flake.11.6" (
    self ? hydraJobs
    && self.lib ? mkBinary
    && self.nixosModules ? default
    && !(self.packages.x86_64-linux ? lib)
    && !(self.packages.aarch64-linux ? lib)
  );

  # ---------------------------------------------------------------- module.1
  # INVENTORY: module.1.1
  inventory-module-1-1 = mkCheck "module.1.1" (nixosOptions.services.ojuny-welcome ? enable);

  # INVENTORY: module.1.2
  inventory-module-1-2 = mkCheck "module.1.2" (
    (configFor [ { services.ojuny-welcome.enable = true; } ]).services.ojuny-welcome.enable
    && !(configFor [ { services.ojuny-welcome.enable = false; } ]).services.ojuny-welcome.enable
    && nixosOptions.services.ojuny-welcome.enable.type.name == "bool"
  );

  # INVENTORY: module.1.3
  inventory-module-1-3 = mkCheck "module.1.3" (
    nixosOptions.services.ojuny-welcome.enable.default == false
  );

  # INVENTORY: module.1.4
  inventory-module-1-4 = mkCheck "module.1.4" (
    lib.hasInfix "first-boot setup wizard" nixosOptions.services.ojuny-welcome.enable.description
  );

  # INVENTORY: module.1.5
  inventory-module-1-5 = mkCheck "module.1.5" (
    rejects (configFor [ { services.ojuny-welcome.enable = "yes"; } ]).services.ojuny-welcome.enable
  );

  # INVENTORY: module.1.6
  inventory-module-1-6 = mkCheck "module.1.6" (!(nixosOptionsWithoutModule ? services.ojuny-welcome));

  # ---------------------------------------------------------------- module.2
  # INVENTORY: module.2.1
  inventory-module-2-1 = mkCheck "module.2.1" (
    nixosOptions.services.ojuny-welcome.package.type.name == "package"
  );

  # INVENTORY: module.2.2
  inventory-module-2-2 = mkCheck "module.2.2" (
    nixosOptions.services.ojuny-welcome.package.default.drvPath
    == self.packages.${system}.default.drvPath
  );

  # INVENTORY: module.2.3
  inventory-module-2-3 = mkCheck "module.2.3" (
    nixosOptions.services.ojuny-welcome.package.default.drvPath
    == self.packages.${pkgs.stdenv.hostPlatform.system}.default.drvPath
  );

  # INVENTORY: module.2.4
  inventory-module-2-4 = mkCheck "module.2.4" (
    let
      cfg = configFor [
        { services.ojuny-welcome.enable = true; }
        { services.ojuny-welcome.package = pkgs.hello; }
      ];
    in
    lib.elem pkgs.hello cfg.environment.systemPackages
  );

  # INVENTORY: module.2.5
  inventory-module-2-5 = mkCheck "module.2.5" (
    let
      withDefault = configFor [ { services.ojuny-welcome.enable = true; } ];
      withOverride = configFor [
        { services.ojuny-welcome.enable = true; }
        { services.ojuny-welcome.package = pkgs.hello; }
      ];
    in
    toString withDefault.environment.etc."xdg/autostart/ojuny-welcome.desktop".source
    == toString withOverride.environment.etc."xdg/autostart/ojuny-welcome.desktop".source
  );

  # INVENTORY: module.2.6
  inventory-module-2-6 = mkCheck "module.2.6" (
    nixosOptions.services.ojuny-welcome.package.description == "The ojuny-welcome package to use."
  );

  # INVENTORY: module.2.7
  inventory-module-2-7 = mkCheck "module.2.7" (
    rejects
      (configFor [
        { services.ojuny-welcome.enable = true; }
        { services.ojuny-welcome.package = "hello"; }
      ]).environment.systemPackages
  );

  # ---------------------------------------------------------------- module.3
  # INVENTORY: module.3.1
  inventory-module-3-1 = mkCheck "module.3.1" (
    let
      cfg = configFor [
        { services.ojuny-welcome.enable = true; }
        { services.ojuny-welcome.package = pkgs.hello; }
      ];
    in
    lib.elem pkgs.hello cfg.environment.systemPackages
  );

  # INVENTORY: module.3.2
  inventory-module-3-2 = mkCheck "module.3.2" (
    let
      cfg = configFor [ { services.ojuny-welcome.enable = false; } ];
    in
    !(lib.elem package cfg.environment.systemPackages)
  );

  # INVENTORY: module.3.3
  inventory-module-3-3 = mkCheck "module.3.3" (
    let
      cfg = configFor [
        { services.ojuny-welcome.enable = true; }
        { services.ojuny-welcome.package = pkgs.hello; }
      ];
    in
    lib.elem pkgs.hello cfg.environment.systemPackages
    && !(lib.elem package cfg.environment.systemPackages)
  );

  # INVENTORY: module.3.4
  inventory-module-3-4 = mkCheck "module.3.4" (
    let
      cfg = configFor [
        { environment.systemPackages = [ pkgs.hello ]; }
        { services.ojuny-welcome.enable = true; }
      ];
    in
    lib.elem pkgs.hello cfg.environment.systemPackages
    && lib.elem package cfg.environment.systemPackages
  );

  # INVENTORY: module.3.5
  inventory-module-3-5 = mkCheck "module.3.5" (
    let
      cfg = configFor [ { services.ojuny-welcome.enable = true; } ];
    in
    lib.count (entry: entry.drvPath == package.drvPath) cfg.environment.systemPackages == 1
  );

  # INVENTORY: module.3.6
  inventory-module-3-6 = mkCheck "module.3.6" (
    lib.hasInfix "environment.systemPackages" moduleSource
    && lib.hasInfix "environment.etc" moduleSource
    && !(lib.hasInfix "environment.sessionVariables" moduleSource)
    && !(lib.hasInfix "environment.variables" moduleSource)
  );

  # ---------------------------------------------------------------- module.4
  # INVENTORY: module.4.1
  inventory-module-4-1 = mkCheck "module.4.1" (
    let
      cfg = configFor [ { services.ojuny-welcome.enable = true; } ];
    in
    cfg.environment.etc ? "xdg/autostart/ojuny-welcome.desktop"
    && cfg.environment.etc."xdg/autostart/ojuny-welcome.desktop" ? source
  );

  # INVENTORY: module.4.2
  inventory-module-4-2 = mkCheck "module.4.2" (
    let
      cfg = configFor [ { services.ojuny-welcome.enable = true; } ];
    in
    baseNameOf (toString cfg.environment.etc."xdg/autostart/ojuny-welcome.desktop".source)
    == "ojuny-welcome.desktop"
  );

  # INVENTORY: module.4.3
  inventory-module-4-3 = mkCheck "module.4.3" (
    let
      cfg = configFor [ { services.ojuny-welcome.enable = true; } ];
    in
    cfg.environment.etc ? "xdg/autostart/ojuny-welcome.desktop"
  );

  # INVENTORY: module.4.6
  inventory-module-4-6 = mkCheck "module.4.6" (
    let
      cfg = configFor [ { services.ojuny-welcome.enable = false; } ];
    in
    !(cfg.environment.etc ? "xdg/autostart/ojuny-welcome.desktop")
  );

  # ---------------------------------------------------------------- binary.1
  # INVENTORY: binary.1.1
  inventory-binary-1-1 = runCheck "binary.1.1" ''
    test -x ${fixtureBinary}/bin/fixture-program
    touch $out
  '';

  # INVENTORY: binary.1.2
  inventory-binary-1-2 = mkCheck "binary.1.2" (
    rejects mismatchBinary.drvPath
    && lib.hasInfix "binary-url.json records a \${info.system} binary, not \${system}" binarySource
  );

  # INVENTORY: binary.1.3
  inventory-binary-1-3 = mkCheck "binary.1.3" (rejects mismatchBinary.drvPath);

  # INVENTORY: binary.1.4
  inventory-binary-1-4 = mkCheck "binary.1.4" (
    lib.hasInfix "\"\${name}: binary-url.json records a \${info.system} binary, not \${system}\"" binarySource
  );

  # INVENTORY: binary.1.5
  inventory-binary-1-5 = mkCheck "binary.1.5" (
    lib.hasInfix "\${info.system}" binarySource && lib.hasInfix "not \${system}" binarySource
  );

  # INVENTORY: binary.1.6
  inventory-binary-1-6 = mkCheck "binary.1.6" (
    rejects mismatchBinary.drvPath
    && lib.hasInfix "assert lib.assertMsg" binarySource
    && lib.hasInfix "fetchurl" binarySource
  );

  # ---------------------------------------------------------------- binary.2
  # INVENTORY: binary.2.1
  inventory-binary-2-1 = runCheck "binary.2.1" ''
    test -f ${fixtureBinary}/libexec/fixture-pkg/dat/nix/store/aaaaaaaa-startup
    test -d ${fixtureBinary}/libexec/fixture-pkg
    touch $out
  '';

  # INVENTORY: binary.2.2
  inventory-binary-2-2 = mkCheck "binary.2.2" (
    lib.hasInfix "sh \"$src\" --extract >/dev/null" binarySource
  );

  # INVENTORY: binary.2.3
  inventory-binary-2-3 = runCheck "binary.2.3" ''
    test -f ${fixtureBinary}/share/fixture.txt
    grep -Fq 'dat/nix/store/"*-startup' ${../nix/binary.nix}
    touch $out
  '';

  # INVENTORY: binary.2.4
  inventory-binary-2-4 = runCheck "binary.2.4" ''
    test -f ${fixtureTwoStartup}/share/fixture.txt
    grep -qx first ${fixtureTwoStartup}/share/fixture.txt
    touch $out
  '';

  # INVENTORY: binary.2.5
  inventory-binary-2-5 = mkCheck "binary.2.5" (
    lib.hasInfix "echo \"binary: could not find the bundled application path\" >&2" binarySource
    && lib.hasInfix "exit 1" binarySource
  );

  # INVENTORY: binary.2.6
  inventory-binary-2-6 = runCheck "binary.2.6" ''
    test -d ${fixtureBinary}/bin
    test -d ${fixtureBinary}/libexec/fixture-pkg
    touch $out
  '';

  # INVENTORY: binary.2.7
  inventory-binary-2-7 = mkCheck "binary.2.7" (
    lib.hasInfix "sh \"$src\" --extract >/dev/null" binarySource
    && !(lib.hasInfix "|| true" binarySource)
  );

  # ---------------------------------------------------------------- binary.3
  # INVENTORY: binary.3.1
  inventory-binary-3-1 = runCheck "binary.3.1" ''
    test -f ${fixtureBinary}/share/fixture.txt
    touch $out
  '';

  # INVENTORY: binary.3.2
  inventory-binary-3-2 = mkCheck "binary.3.2" (
    lib.hasInfix "chmod -R u+w \"$out/share\"" binarySource
  );

  # INVENTORY: binary.3.3
  inventory-binary-3-3 = runCheck "binary.3.3" ''
    test ! -e ${fixtureNoShare}/share
    touch $out
  '';

  # INVENTORY: binary.3.4
  inventory-binary-3-4 = runCheck "binary.3.4" ''
    test -f ${fixtureBinary}/bin/fixture-program
    touch $out
  '';

  # INVENTORY: binary.3.5
  inventory-binary-3-5 = runCheck "binary.3.5" ''
    head -n1 ${fixtureBinary}/bin/fixture-program | grep -Fq '#!'
    grep -Fq 'set -eu' ${fixtureBinary}/bin/fixture-program
    touch $out
  '';

  # INVENTORY: binary.3.6
  inventory-binary-3-6 = runCheck "binary.3.6" ''
    grep -Fq 'cd "${fixtureBinary}/libexec/fixture-pkg/dat"' ${fixtureBinary}/bin/fixture-program
    grep -Fq '. ../env' ${fixtureBinary}/bin/fixture-program
    grep -Fq 'exec ../run "$@"' ${fixtureBinary}/bin/fixture-program
    touch $out
  '';

  # INVENTORY: binary.3.7
  inventory-binary-3-7 = runCheck "binary.3.7" ''
    test "$(stat -c %a ${fixtureBinary}/bin/fixture-program)" = 555
    touch $out
  '';

  # INVENTORY: binary.3.8
  inventory-binary-3-8 = runCheck "binary.3.8" ''
    test -f ${fixtureCustomNames}/bin/prog-name
    test -d ${fixtureCustomNames}/libexec/pkg-name
    touch $out
  '';

  # INVENTORY: binary.3.9
  inventory-binary-3-9 = runCheck "binary.3.9" ''
    test -f ${fixturePostInstall}/postinstall-ran
    touch $out
  '';

  # ---------------------------------------------------------------- binary.4
  # INVENTORY: binary.4.1
  inventory-binary-4-1 = mkCheck "binary.4.1" (
    fixtureBinary.meta.description == "fixture/repo pre-built Linux binary (v0.0.0)"
  );

  # INVENTORY: binary.4.2
  inventory-binary-4-2 = mkCheck "binary.4.2" (
    fixtureBinary.meta.homepage == "https://github.com/fixture/repo"
  );

  # INVENTORY: binary.4.3
  inventory-binary-4-3 = mkCheck "binary.4.3" (
    lib.elem lib.sourceTypes.binaryNativeCode fixtureBinary.meta.sourceProvenance
  );

  # INVENTORY: binary.4.4
  inventory-binary-4-4 = mkCheck "binary.4.4" (
    fixtureBinary.meta.mainProgram == "fixture-program"
    && fixtureCustomNames.meta.mainProgram == "prog-name"
  );

  # INVENTORY: binary.4.5
  inventory-binary-4-5 = mkCheck "binary.4.5" (fixtureBinary.meta.platforms == [ system ]);

  # INVENTORY: binary.4.6
  inventory-binary-4-6 = mkCheck "binary.4.6" (
    fixtureBinary.pname == "fixture-pkg" && fixtureBinary.version == "0.0.0"
  );

  # INVENTORY: binary.4.7
  inventory-binary-4-7 = mkCheck "binary.4.7" (fixtureBinary.dontUnpack && fixtureBinary.dontFixup);

  # INVENTORY: binary.4.8
  inventory-binary-4-8 = mkCheck "binary.4.8" (
    !onX86
    ||
      binaryPackage.src.drvPath == (pkgs.fetchurl {
        inherit (latestPackage) url hash;
        name = latestPackage.file;
      }).drvPath
  );

  # ---------------------------------------------------------------- build.1
  # INVENTORY: build.1.1
  inventory-build-1-1 = runCheck "build.1.1" ''
    test -f ${src}/Cargo.toml
    test -f ${src}/src/main.rs
    touch $out
  '';

  # INVENTORY: build.1.2
  inventory-build-1-2 = runCheck "build.1.2" ''
    test ! -e ${src}/target
    test ! -e ${src}/.git
    test ! -e ${src}/result
    touch $out
  '';

  # INVENTORY: build.1.3
  inventory-build-1-3 = runCheck "build.1.3" ''
    test -d ${src}/nix-settings-gui
    test -f ${src}/nix-settings-gui/Cargo.toml
    touch $out
  '';

  # INVENTORY: build.1.4
  inventory-build-1-4 = runCheck "build.1.4" ''
    grep -Fq 'path = "nix-settings-gui"' ${src}/Cargo.toml
    touch $out
  '';

  # INVENTORY: build.1.5
  inventory-build-1-5 = runCheck "build.1.5" ''
    ! grep -Fq '../nix-settings-gui' ${src}/Cargo.toml
    touch $out
  '';

  # INVENTORY: build.1.6
  inventory-build-1-6 = mkCheck "build.1.6" (src.name == "ojuny-welcome-src");

  # INVENTORY: build.1.7
  inventory-build-1-7 = runCheck "build.1.7" ''
    test -f ${src}/src/main.rs
    test -f ${src}/src/config.rs
    test -f ${src}/src/pages.rs
    touch $out
  '';

  # INVENTORY: build.1.8
  inventory-build-1-8 = mkCheck "build.1.8" (
    lib.hasInfix "nix-settings-gui.outPath" flakeSource
    && lib.hasInfix "cp -r \${clean nix-settings-gui.outPath}" flakeSource
  );

  # ---------------------------------------------------------------- build.2
  # INVENTORY: build.2.1
  inventory-build-2-1 = mkCheck "build.2.1" (
    provides [ "pkg-config" "wrap-gapps-hook" "mold" ] package.nativeBuildInputs
  );

  # INVENTORY: build.2.2
  inventory-build-2-2 = mkCheck "build.2.2" (
    provides [ "gtk4" "libadwaita" "glib" ] package.buildInputs
  );

  # INVENTORY: build.2.3
  inventory-build-2-3 = mkCheck "build.2.3" (package.RUSTFLAGS == "-C link-arg=-fuse-ld=mold");

  # INVENTORY: build.2.5
  inventory-build-2-5 = mkCheck "build.2.5" (package.doCheck && lib.hasInfix "cargo" flakeSource);

  # INVENTORY: build.2.6
  inventory-build-2-6 = mkCheck "build.2.6" (
    package.TINTED_SCHEMES_DIR != ""
    && lib.hasInfix "TINTED_SCHEMES_DIR = \"\${tinted-theming}\"" flakeSource
  );

  # INVENTORY: build.2.7
  inventory-build-2-7 = mkCheck "build.2.7" (
    lib.hasInfix "cargoLock.lockFile = ./Cargo.lock" flakeSource && builtins.pathExists ../Cargo.lock
  );

  # INVENTORY: build.2.8
  inventory-build-2-8 = mkCheck "build.2.8" (
    package.pname == "ojuny-welcome" && package.version == "0.1.0"
  );

  # INVENTORY: build.2.9
  inventory-build-2-9 = mkCheck "build.2.9" (
    lib.hasInfix "cargoLock.lockFile = ./Cargo.lock" flakeSource
    && !(lib.hasInfix "cargoLock.lockFile = null" flakeSource)
  );

  # ---------------------------------------------------------------- build.3
  # INVENTORY: build.3.1
  inventory-build-3-1 = mkCheck "build.3.1" (
    lib.hasInfix "gappsWrapperArgs+=(--prefix PATH : \"\${runtimePath}\")" flakeSource
  );

  # ---------------------------------------------------------------- build.4
  # INVENTORY: build.4.1
  inventory-build-4-1 = runCheck "build.4.1" ''
    test -f ${testPackage}/share/applications/org.ojuny.Welcome.desktop
    touch $out
  '';

  # INVENTORY: build.4.6
  inventory-build-4-6 = mkCheck "build.4.6" (
    lib.hasInfix "install -Dm644 \${./org.ojuny.Welcome.desktop}" flakeSource
    && builtins.pathExists ../org.ojuny.Welcome.desktop
  );

  # ---------------------------------------------------------------- docs.3
  # INVENTORY: docs.3.3
  inventory-docs-3-3 = mkCheck "docs.3.3" (
    lib.hasInfix "nix-settings-gui.url = \"github:ojuny-project/nix-settings-gui\"" flakeSource
  );
}
