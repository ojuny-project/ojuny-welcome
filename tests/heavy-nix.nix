{
  self,
  pkgs,
  ...
}:
{
  # INVENTORY: module.4.7
  module-4-7 = pkgs.testers.nixosTest {
    name = "ojuny-welcome-autostart-permissions";
    nodes.machine = {
      imports = [ self.nixosModules.default ];
      system.stateVersion = "26.05";
      services.ojuny-welcome.enable = true;
      users.users.tester = {
        isNormalUser = true;
      };
    };
    testScript = ''
      start_all()
      machine.wait_for_unit("multi-user.target")
      file = "/etc/xdg/autostart/ojuny-welcome.desktop"
      machine.succeed(f"test -f {file}")
      owner_mode = machine.succeed(f"stat -c '%U %a' {file}").strip()
      assert owner_mode == "root 644", owner_mode
      machine.succeed(f"su - tester -c 'test -r {file}'")
    '';
  };
}
