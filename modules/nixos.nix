self: {
  config,
  lib,
  pkgs,
  ...
}:
with lib; let
  cfg = config.services.ojuny-welcome;
in {
  options.services.ojuny-welcome = {
    enable = mkEnableOption "ojuny-welcome, the first-boot setup wizard";

    package = mkOption {
      type = types.package;
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
      description = "The ojuny-welcome package to use.";
    };

    completed = mkOption {
      type = types.bool;
      default = false;
      description = "Mark setup complete by writing a system-wide state file and pointing OJUNY_WELCOME_CONFIG at it.";
    };
  };

  config = mkIf cfg.enable {
    environment.systemPackages = [cfg.package];
    environment.etc."xdg/autostart/ojuny-welcome.desktop".source = ../ojuny-welcome.desktop;

    environment.sessionVariables = mkIf cfg.completed {
      OJUNY_WELCOME_CONFIG = "/etc/ojuny-welcome/config.json";
    };

    environment.etc = mkIf cfg.completed {
      "ojuny-welcome/config.json".text = ''
        {"setup_completed": true, "completed_at": "0"}
      '';
    };
  };
}
