#!/usr/bin/env bash
# Keep models/smithy-build.json aligned with the local dependencies/smithy-rs checkout.
# The script derives smithy-rs codegenVersion, verifies the matching Maven local artifacts
# exist, patches local POM metadata if needed, and rewrites codegen-client/server versions.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
smithy_rs_root="${SMITHY_RS_ROOT:-"$repo_root/dependencies/smithy-rs"}"
smithy_build="$repo_root/models/smithy-build.json"
kotlin_version="${KOTLIN_STDLIB_VERSION:-2.1.0}"
m2_repo="${MAVEN_LOCAL_REPO:-"$HOME/.m2/repository"}"

derive_codegen_version() {
  local gradle_properties="$smithy_rs_root/gradle.properties"
  if [[ ! -f "$gradle_properties" ]]; then
    echo "Unable to find $gradle_properties" >&2
    return 1
  fi

  sed -nE 's/^[[:space:]]*codegenVersion[[:space:]]*=[[:space:]]*([^[:space:]]+).*/\1/p' "$gradle_properties" | head -n 1
}

if [[ ! -d "$smithy_rs_root/rust-runtime" ]]; then
  echo "smithy-rs is missing. Clone it into dependencies/smithy-rs first." >&2
  exit 1
fi

codegen_version="${SMITHY_RS_CODEGEN_VERSION:-"$(derive_codegen_version)"}"
if [[ -z "$codegen_version" ]]; then
  echo "Unable to determine smithy-rs codegenVersion from $smithy_rs_root/gradle.properties" >&2
  exit 1
fi

for artifact in codegen-core codegen-client codegen-server; do
  pom="$m2_repo/software/amazon/smithy/rust/$artifact/$codegen_version/$artifact-$codegen_version.pom"
  if [[ ! -f "$pom" ]]; then
    echo "Missing local Maven artifact: $pom" >&2
    echo "Run 'make publish-codegen-jar' to publish smithy-rs codegen $codegen_version from $smithy_rs_root." >&2
    exit 1
  fi
  if grep -q "<version>unspecified</version>" "$pom"; then
    perl -0pi -e "s#(<groupId>org\\.jetbrains\\.kotlin</groupId>\\s*<artifactId>kotlin-stdlib-jdk8</artifactId>\\s*<scope>runtime</scope>\\s*)<version>unspecified</version>#\${1}<version>$kotlin_version</version>#g" "$pom"
  fi
done

perl -0pi -e \
  "s#software\\.amazon\\.smithy\\.rust:codegen-(client|server):[^\"]+#software.amazon.smithy.rust:codegen-\$1:$codegen_version#g" \
  "$smithy_build"

if ! grep -q "software.amazon.smithy.rust:codegen-client:$codegen_version" "$smithy_build"; then
  echo "models/smithy-build.json does not reference codegen-client:$codegen_version" >&2
  exit 1
fi

if ! grep -q "software.amazon.smithy.rust:codegen-server:$codegen_version" "$smithy_build"; then
  echo "models/smithy-build.json does not reference codegen-server:$codegen_version" >&2
  exit 1
fi
