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
  cfg = config.services.realtek-mic-effects;
  package = pkgs.realtek-mic-effects or (pkgs.callPackage ./package.nix { src = self; });

  spaPluginDir = "${package}/lib/spa-0.2:${config.services.pipewire.package}/lib/spa-0.2";
in
{
  options.services.realtek-mic-effects = {
    enable = lib.mkEnableOption "Realtek microphone effects for PipeWire";

    sidetone.enable = lib.mkEnableOption ''
      the declarative sidetone systemd user service.
      Use this option instead of realtek-mic-sidetone to manage sidetone on NixOS
    '';
  };

  config = lib.mkMerge [
    {
      assertions = [
        {
          assertion = !cfg.enable || config.services.pipewire.enable;
          message = "services.realtek-mic-effects.enable requires services.pipewire.enable = true.";
        }
        {
          assertion = !cfg.sidetone.enable || cfg.enable;
          message = "services.realtek-mic-effects.sidetone.enable requires services.realtek-mic-effects.enable = true.";
        }
        {
          assertion = !cfg.sidetone.enable || !config.services.pipewire.systemWide;
          message = "services.realtek-mic-effects.sidetone.enable requires services.pipewire.systemWide = false.";
        }
      ];
    }

    (lib.mkIf cfg.enable {
      environment.systemPackages = [ package ];

      systemd.packages = [ package ];

      # PipeWire resolves SPA plugins through its compile-time plugin directory.
      # Include both the package tree and the original PipeWire tree.
      systemd.services.pipewire.environment.SPA_PLUGIN_DIR = lib.mkIf config.services.pipewire.systemWide spaPluginDir;
      systemd.user.services.pipewire.environment.SPA_PLUGIN_DIR = lib.mkIf (
        !config.services.pipewire.systemWide
      ) spaPluginDir;

      services.pipewire.extraConfig.pipewire."60-realtek-mic-effects" = {
        "context.modules" = [
          {
            name = "libpipewire-module-echo-cancel";
            flags = [
              "ifexists"
              "nofail"
            ];
            args = {
              "library.name" = "aec/libspa-aec-realtek";
              "monitor.mode" = true;
              "aec.args" = {
                "realtek.hpf" = true;
                "realtek.hpf_hz" = 100.0;
                "realtek.aec" = true;
                "realtek.delay_est" = true;
                "realtek.echo_tail_ms" = 170.0;
                "realtek.ns" = true;
                "realtek.ns_floor_db" = -18.0;
                "realtek.echo_floor_db" = -34.0;
                "realtek.gain_db" = 0.0;
              };
              "capture.props" = {
                "node.passive" = true;
              };
              "source.props" = {
                "node.name" = "realtek_mic_effects_source";
                "node.description" = "Realtek Mic Effects (AEC + NS)";
              };
            };
          }
        ];
      };

      services.pipewire.extraLv2Packages = [ package ];
    })

    (lib.mkIf (cfg.enable && cfg.sidetone.enable) {
      systemd.user.services.realtek-mic-sidetone.wantedBy = [ "pipewire.service" ];
    })
  ];
}
