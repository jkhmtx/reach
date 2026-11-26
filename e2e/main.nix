{pkgs}:
pkgs.runCommand "e2e" {
}
(builtins.readFile ./build.sh)
