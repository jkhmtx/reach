#!/usr/bin/env bash

set -Eeuo pipefail

export SCRIPT_NAME="${SCRIPT_NAME}"

root="$(git rev-parse --show-toplevel)"
cd "${root}" || exit 1

echo Building '#scripts.'"${SCRIPT_NAME}"
out_path="$(nix --print-build-logs build '#scripts.'"${SCRIPT_NAME}" --print-out-paths)"

if test -x "${out_path}"/bin/"${SCRIPT_NAME}"; then
  "${out_path}"/bin/"${SCRIPT_NAME}" "${@}"
fi
