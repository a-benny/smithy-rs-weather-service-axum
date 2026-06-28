#!/usr/bin/env bash
# Publish the local dependencies/smithy-rs codegen and runtime artifacts to Maven local.
# This derives the codegen artifact version from the checked-out smithy-rs tree, patches
# known local POM metadata issues, and keeps models/smithy-build.json in sync.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
smithy_rs_root="${SMITHY_RS_ROOT:-"$repo_root/dependencies/smithy-rs"}"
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

if [[ -z "${JAVA_HOME:-}" ]] && command -v /usr/libexec/java_home >/dev/null 2>&1; then
  export JAVA_HOME="$(/usr/libexec/java_home -v 21)"
fi

if [[ ! -d "$smithy_rs_root/rust-runtime" ]]; then
  echo "smithy-rs is missing. Clone it into dependencies/smithy-rs first." >&2
  exit 1
fi

codegen_version="${SMITHY_RS_CODEGEN_VERSION:-"$(derive_codegen_version)"}"
if [[ -z "$codegen_version" ]]; then
  echo "Unable to determine smithy-rs codegenVersion from $smithy_rs_root/gradle.properties" >&2
  exit 1
fi

cd "$smithy_rs_root"
./gradlew \
  :codegen-core:publishToMavenLocal \
  :codegen-traits:publishToMavenLocal \
  :rust-runtime:publishToMavenLocal \
  :codegen-client:publishToMavenLocal \
  :codegen-server:publishToMavenLocal \
  --quiet

for artifact in codegen-core codegen-client codegen-server; do
  pom="$m2_repo/software/amazon/smithy/rust/$artifact/$codegen_version/$artifact-$codegen_version.pom"
  if [[ ! -f "$pom" ]]; then
    echo "Expected Maven local artifact was not published: $pom" >&2
    echo "Local smithy-rs codegenVersion is $codegen_version." >&2
    exit 1
  fi
  if grep -q "<version>unspecified</version>" "$pom"; then
    perl -0pi -e "s#(<groupId>org\\.jetbrains\\.kotlin</groupId>\\s*<artifactId>kotlin-stdlib-jdk8</artifactId>\\s*<scope>runtime</scope>\\s*)<version>unspecified</version>#\${1}<version>$kotlin_version</version>#g" "$pom"
  fi
done

"$repo_root/scripts/sync-smithy-build-codegen-version.sh"
