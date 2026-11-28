#shellcheck shell=bash

set -Eeuo pipefail

tmp="$(mktemp -d)"

trap 'rm -rf "${tmp}"' EXIT

export out="${out}"

set +e
reach --help 2>"${tmp}"/stderr >"${tmp}"/stdout
exit_code="${?}"
set -e

grep --extended-regexp --quiet 'help\s+Print help' "${tmp}"/stderr || {
  echo
  echo 'FAILED: reach --help failed to print "help" text on stderr!'
  echo 'got:'
  echo
  cat "${tmp}"/stderr || echo 'No file!'

  exit 1
} >&2

{ test -f "${tmp}"/stdout && ! test -s "${tmp}"/stdout; } || {
  echo
  echo 'FAILED: reach --help printed to stdout!'
  echo 'got:'
  echo
  cat "${tmp}"/stdout || echo 'No file!'

  exit 1
} >&2

test "${exit_code}" = 126 || {
  echo
  echo 'FAILED: reach --help had the wrong exit code!'
  echo 'got:'
  echo
  echo "${exit_code}"

  exit 1
} >&2

touch "${out}"
