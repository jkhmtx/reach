{pkgs, ...}:
pkgs.writeShellApplication {
  name = "write-direnv-script-bins";
  runtimeInputs = [
    pkgs.git
    pkgs.jq
    pkgs.nix
  ];

  runtimeEnv = {
    DIRENV_SCRIPT_BIN_SH = ./direnv-script-bin.sh;
  };

  text = builtins.readFile ./run.sh;
}
