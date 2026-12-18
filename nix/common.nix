# Shared by nixos-module.nix and hm-module.nix: the options and the checks.
# The app is a PER-USER service: it serves the page on loopback to the user
# whose session it runs in, and starts that user's RStudio (the Rstudio
# page). So both modules install `r.service` as a systemd USER unit. No
# sandboxing options (NoNewPrivileges and the like): "Install R" runs
# pkexec from the unit, and a setuid program inherits the unit's limits.
self:
{ lib, pkgs }:
let
  inherit (lib) mkOption mkEnableOption types;
in
{
  options = {
    enable = mkEnableOption "the r web app (a user service on 127.0.0.1:3400)";

    package = mkOption {
      type = types.package;
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.r-app;
      defaultText = lib.literalExpression "r.packages.\${system}.r-app";
      description = "The r-app package: the backend with its web bundle beside it.";
    };

    settings = mkOption {
      type = types.attrsOf (types.oneOf [ types.str types.int types.bool ]);
      default = { };
      example = {
        R_APP_LISTEN = "127.0.0.1:3401";
      };
      description = ''
        R_APP_* settings (`r-backend print-env-template` lists them),
        set in the unit's environment. They win over the user's settings
        file, ~/.config/r/env. Nothing secret: these land in the
        world-readable Nix store, so a password goes in that file (mode 600)
        and is refused here.
      '';
    };
  };

  # Booleans as the app reads them: 1 / 0.
  environment = settings:
    lib.mapAttrs (_: v: if builtins.isBool v then (if v then "1" else "0") else toString v) settings;

  assertions = settings: [
    {
      assertion = !(lib.any (n: lib.hasInfix "PASSWORD" n || lib.hasInfix "SECRET" n) (lib.attrNames settings));
      message = "services.r-app.settings: no passwords - the Nix store is world-readable. Put it in ~/.config/r/env (chmod 600).";
    }
  ];
}
