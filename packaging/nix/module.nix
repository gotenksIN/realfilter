{
  self,
}:
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.services.realfilter;
  package = pkgs.realfilter or (pkgs.callPackage ./package.nix { src = self; });

  spaPluginDir = "${package}/lib/spa-0.2:${config.services.pipewire.package}/lib/spa-0.2";
in
{
  options.services.realfilter = {
    enable = lib.mkEnableOption "RealFilter microphone effects for PipeWire";

    sidetone.enable = lib.mkEnableOption ''
      the declarative sidetone systemd user service.
      Use this option instead of realfilter-sidetone to manage sidetone on NixOS
    '';
  };

  config = lib.mkMerge [
    {
      assertions = [
        {
          assertion = !cfg.enable || config.services.pipewire.enable;
          message = "services.realfilter.enable requires services.pipewire.enable = true.";
        }
        {
          assertion = !cfg.sidetone.enable || cfg.enable;
          message = "services.realfilter.sidetone.enable requires services.realfilter.enable = true.";
        }
        {
          assertion = !cfg.sidetone.enable || !config.services.pipewire.systemWide;
          message = "services.realfilter.sidetone.enable requires services.pipewire.systemWide = false.";
        }
      ];
    }

    (lib.mkIf cfg.enable {
      environment.systemPackages = [ package ];
      # realfilter-gui copies the packaged drop-in from here before its first save.
      environment.pathsToLink = [ "/share/pipewire" ];

      systemd.packages = [ package ];

      # PipeWire resolves SPA plugins through its compile-time plugin directory.
      # Include both the package tree and the original PipeWire tree.
      systemd.services.pipewire.environment.SPA_PLUGIN_DIR = lib.mkIf config.services.pipewire.systemWide spaPluginDir;
      systemd.user.services.pipewire.environment.SPA_PLUGIN_DIR = lib.mkIf (
        !config.services.pipewire.systemWide
      ) spaPluginDir;

      # Matches config/60-realfilter.conf, so a copy that realfilter-gui saves replaces this one.
      services.pipewire.extraConfig.pipewire."60-realfilter" = {
        "context.properties" = {
          "realfilter.config" = "system";
        };
        "context.modules" = [
          {
            name = "libpipewire-module-echo-cancel";
            flags = [
              "ifexists"
              "nofail"
            ];
            condition = [ { "realfilter.config" = "system"; } ];
            args = {
              "library.name" = "aec/libspa-aec-realfilter";
              "monitor.mode" = true;
              "aec.args" = {
                "realfilter.hpf" = true;
                "realfilter.hpf_hz" = 100.0;
                "realfilter.aec" = true;
                "realfilter.delay_est" = true;
                "realfilter.echo_tail_ms" = 170.0;
                "realfilter.ns" = true;
                "realfilter.ns_floor_db" = -18.0;
                "realfilter.echo_floor_db" = -34.0;
                "realfilter.gain_db" = 0.0;
              };
              "capture.props" = {
                "node.name" = "realfilter_capture";
                "node.passive" = true;
              };
              "source.props" = {
                "node.name" = "realfilter_source";
                "node.description" = "RealFilter (AEC + NS)";
              };
            };
          }
        ];
      };

      services.pipewire.extraLv2Packages = [ package ];
    })

    (lib.mkIf (cfg.enable && cfg.sidetone.enable) {
      systemd.user.services.realfilter-sidetone.wantedBy = [ "pipewire.service" ];
    })
  ];
}
