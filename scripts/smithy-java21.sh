#!/usr/bin/env bash
# Run the installed Smithy CLI with Java 21 when available.
# The wrapper bypasses launcher Java selection by invoking the CLI main class directly,
# which keeps Smithy codegen stable on machines with multiple JDKs installed.
set -euo pipefail

smithy_bin="${SMITHY_BIN:-$(command -v smithy)}"
if [[ -z "$smithy_bin" ]]; then
  echo "smithy CLI not found on PATH" >&2
  exit 127
fi

while [[ -L "$smithy_bin" ]]; do
  link="$(readlink "$smithy_bin")"
  if [[ "$link" = /* ]]; then
    smithy_bin="$link"
  else
    smithy_bin="$(cd "$(dirname "$smithy_bin")" && pwd)/$link"
  fi
done

app_home="$(cd "$(dirname "$smithy_bin")/.." && pwd)"
java_home="${JAVA_HOME:-}"
if [[ -z "$java_home" ]] && command -v /usr/libexec/java_home >/dev/null 2>&1; then
  java_home="$(/usr/libexec/java_home -v 21)"
fi
java_cmd="${java_home:+$java_home/bin/}java"

exec "$java_cmd" \
  -XX:-UsePerfData \
  -classpath "$app_home/lib/*" \
  software.amazon.smithy.cli.SmithyCli \
  "$@"
