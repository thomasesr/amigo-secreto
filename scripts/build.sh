#!/usr/bin/env bash
#
# Build the Amigo Secreto container image.
#
# Tags every build with the exact git commit it came from, so a running
# container can always be traced back to source. Without that, "latest" is the
# only label and nobody can tell which code is in production.
#
# Usage: scripts/build.sh [options]
#   -t, --tag TAG        extra tag to apply (repeatable)
#   -r, --registry HOST  prefix images with HOST/ (e.g. ghcr.io/thomasesr)
#   -p, --push           push every tag after a successful build
#       --platform LIST  target platforms (e.g. linux/amd64,linux/arm64)
#       --no-cache       build from scratch, ignoring layer cache
#       --run [PORT]     run the image locally after building (default 8080)
#   -h, --help           show this message

set -euo pipefail

# Resolve paths from the script's own location so the script works from any
# working directory; the build context must be the repo root, not $PWD.
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd -- "${SCRIPT_DIR}/.." && pwd)"

IMAGE_NAME="${IMAGE_NAME:-amigo-secreto}"
REGISTRY=""
PLATFORM=""
PUSH=0
NO_CACHE=0
RUN_PORT=""
EXTRA_TAGS=()

die() { printf 'error: %s\n' "$*" >&2; exit 1; }
info() { printf '\033[1;36m==>\033[0m %s\n' "$*"; }

usage() { awk 'NR>2 && /^#/ { sub(/^# ?/, ""); print; next } NR>2 { exit }' "${BASH_SOURCE[0]}"; }

while [[ $# -gt 0 ]]; do
  case "$1" in
    -t|--tag)      [[ $# -ge 2 ]] || die "$1 needs a value"; EXTRA_TAGS+=("$2"); shift 2 ;;
    -r|--registry) [[ $# -ge 2 ]] || die "$1 needs a value"; REGISTRY="${2%/}"; shift 2 ;;
    -p|--push)     PUSH=1; shift ;;
    --platform)    [[ $# -ge 2 ]] || die "$1 needs a value"; PLATFORM="$2"; shift 2 ;;
    --no-cache)    NO_CACHE=1; shift ;;
    --run)
      # Optional argument: only consume $2 when it looks like a port number.
      if [[ "${2:-}" =~ ^[0-9]+$ ]]; then RUN_PORT="$2"; shift 2; else RUN_PORT=8080; shift; fi ;;
    -h|--help)     usage; exit 0 ;;
    *)             die "unknown option: $1 (try --help)" ;;
  esac
done

# Podman is CLI-compatible for everything used here, so accept either rather
# than hard-failing on machines that only have one of them installed.
ENGINE="$(command -v docker || command -v podman || true)"
[[ -n "$ENGINE" ]] || die "neither docker nor podman found in PATH"
info "engine: $ENGINE"

# Version label: short commit sha, suffixed when the tree has uncommitted
# changes, because such an image does not correspond to any pushed commit.
if git -C "$REPO_ROOT" rev-parse --git-dir >/dev/null 2>&1; then
  VERSION="$(git -C "$REPO_ROOT" rev-parse --short HEAD)"
  # --porcelain, not `diff --quiet`: an untracked file still lands in the
  # image through COPY, so the build does not match the commit either.
  [[ -z "$(git -C "$REPO_ROOT" status --porcelain)" ]] || VERSION="${VERSION}-dirty"
else
  VERSION="nogit"
fi

prefix() { [[ -n "$REGISTRY" ]] && printf '%s/%s' "$REGISTRY" "$1" || printf '%s' "$1"; }

TAGS=("$(prefix "${IMAGE_NAME}:${VERSION}")" "$(prefix "${IMAGE_NAME}:latest")")
if [[ ${#EXTRA_TAGS[@]} -gt 0 ]]; then
  for t in "${EXTRA_TAGS[@]}"; do TAGS+=("$(prefix "${IMAGE_NAME}:${t}")"); done
fi

BUILD_ARGS=(build)
for t in "${TAGS[@]}"; do BUILD_ARGS+=(--tag "$t"); done
if [[ $NO_CACHE -eq 1 ]]; then BUILD_ARGS+=(--no-cache); fi
if [[ -n "$PLATFORM" ]]; then BUILD_ARGS+=(--platform "$PLATFORM"); fi

# The Dockerfile uses BuildKit cache mounts for ~/.cargo and target/. Without
# BuildKit those lines are errors, not a slow path, so force it on.
export DOCKER_BUILDKIT=1
BUILD_ARGS+=(--file "${REPO_ROOT}/Dockerfile" "$REPO_ROOT")

info "building ${TAGS[0]}"
"$ENGINE" "${BUILD_ARGS[@]}"
info "built: ${TAGS[*]}"

if [[ $PUSH -eq 1 ]]; then
  # Refuse to publish a build that does not match a commit: the image would be
  # unreproducible and untraceable the moment the working tree changes again.
  if [[ "$VERSION" == *-dirty || "$VERSION" == nogit ]]; then
    die "refusing to push ${VERSION}: commit your changes first"
  fi
  for t in "${TAGS[@]}"; do info "pushing $t"; "$ENGINE" push "$t"; done
fi

if [[ -n "$RUN_PORT" ]]; then
  # Replace any previous container of the same name, otherwise the run fails
  # on a stale one and the named volume keeps the database across restarts.
  info "starting container on port ${RUN_PORT}"
  "$ENGINE" rm -f amigo-secreto >/dev/null 2>&1 || true
  "$ENGINE" run -d --name amigo-secreto \
    --restart unless-stopped \
    -p "${RUN_PORT}:8080" \
    -v amigo-data:/data \
    "${TAGS[0]}"
  info "http://localhost:${RUN_PORT}"
fi
