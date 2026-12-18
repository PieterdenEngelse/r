# NixOS: `services.r-app.enable = true;` installs r-backend and a user
# unit that every user's systemd starts at login. Per user, like the
# packages for other distros: each user gets their own settings file
# (~/.config/r/env, written from the template on first start).
#
#   inputs.r.url = "git+file:///path/to/r";   # or a git URL
#   imports = [ inputs.r.nixosModules.default ];
#   services.r-app.enable = true;
self:
{ config, lib, pkgs, ... }:
let
  common = import ./common.nix self { inherit lib pkgs; };
  cfg = config.services.r-app;
in
{
  options.services.r-app = common.options;

  config = lib.mkIf cfg.enable {
    assertions = common.assertions cfg.settings;
    environment.systemPackages = [ cfg.package ];

    systemd.user.services.r = {
      description = "r web app (loopback only)";
      wantedBy = [ "default.target" ];
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      environment = common.environment cfg.settings;
      # Keep the user manager's PATH (it includes the user's profile): the
      # Rstudio page finds R and RStudio on it, and installs them with nix.
      # The default would replace it with coreutils & co.
      enableDefaultPath = false;
      serviceConfig = {
        ExecStart = lib.getExe cfg.package;
        Restart = "on-failure";
        RestartSec = "5s";
      };
    };
  };
}
