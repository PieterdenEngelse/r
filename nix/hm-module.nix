# Home Manager: the same user service for one user, on NixOS or any distro
# with Nix.
#
#   imports = [ inputs.r.homeManagerModules.default ];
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
    home.packages = [ cfg.package ];

    systemd.user.services.r = {
      Unit = {
        Description = "r web app (loopback only)";
        After = [ "network-online.target" ];
        Wants = [ "network-online.target" ];
      };
      Service = {
        ExecStart = lib.getExe cfg.package;
        Environment = lib.mapAttrsToList (n: v: "${n}=${v}") (common.environment cfg.settings);
        Restart = "on-failure";
        RestartSec = "5s";
      };
      Install.WantedBy = [ "default.target" ];
    };
  };
}
