{
  pkgs,
  reach,
  ...
}:
pkgs.runCommand "e2e" {
  nativeBuildInputs = [reach pkgs.gnugrep];
}
(builtins.readFile ./build.sh)
