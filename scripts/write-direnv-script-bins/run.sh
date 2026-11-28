#!/usr/bin/env bash

set -Eeuo pipefail

export DIRENV_SCRIPT_BIN_SH="${DIRENV_SCRIPT_BIN_SH}"

tmp="$(mktemp)"
trap 'rm -rf "${tmp}"' EXIT

root="$(git rev-parse --show-toplevel)"
cd "${root}" || exit 1

nix eval '#index.scripts' --apply 'builtins.attrNames' --json | jq --raw-output '.[]' >"${tmp}"

mkdir -p .direnv/scripts/bin

while read -r script_name; do
  {
    echo '#!/usr/bin/env bash'
    echo
    # shellcheck disable=2016
    echo SCRIPT_NAME="${script_name}" exec "${DIRENV_SCRIPT_BIN_SH}" '"${@}"'
  } >.direnv/scripts/bin/script."${script_name}"

done <"${tmp}"

chmod +x .direnv/scripts/bin/*

echo .direnv/scripts/bin
