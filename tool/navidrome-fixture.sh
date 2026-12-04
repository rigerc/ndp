#!/usr/bin/env bash
# Navidrome test fixture for the ndp-navidrome integration tests.
#
#   tool/navidrome-fixture.sh up   [--version X] [--port N]
#   tool/navidrome-fixture.sh down [--version X]     (no version: stop all fixtures)
#   tool/navidrome-fixture.sh env  [--version X]
#   tool/navidrome-fixture.sh versions               (pinned versions as a JSON array)
#
# `up` generates a small tagged library with ffmpeg (cached in
# target/navidrome-fixture/music), starts a pinned deluan/navidrome container,
# creates the admin user, adds a second music library, waits for the scan and
# prints NDP_NAVIDROME_URL, NDP_NAVIDROME_USER and NDP_NAVIDROME_PASSWORD as
# KEY=value lines on stdout. Progress goes to stderr, so
#   export $(tool/navidrome-fixture.sh up | grep '^NDP_')
# works in a shell and `>> "$GITHUB_ENV"` works in CI.
#
# Needs: docker, ffmpeg (with libopus, libmp3lame, wmav2), curl, jq.
# Set DOCKER_CONTEXT to pick a Docker context (default: the current one).

set -euo pipefail

# The two latest stable Navidrome releases as of December 2026.
# The first one is the default.
PINNED_VERSIONS=(0.65.0 0.64.2)
IMAGE=deluan/navidrome
USER_NAME=segue
USER_PASSWORD=segue-fixture-pw

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
CACHE="$ROOT/target/navidrome-fixture"
MUSIC="$CACHE/music"
STAMP="$MUSIC/.generated-v2"

log() { printf '[navidrome-fixture] %s\n' "$*" >&2; }
die() { log "error: $*"; exit 1; }
container_name() { printf 'ndp-navidrome-fixture-%s' "$1"; }

for tool in docker ffmpeg curl jq; do
  command -v "$tool" >/dev/null || die "$tool is required"
done

# ---------------------------------------------------------------------------
# Library generation
# ---------------------------------------------------------------------------

# track <dir> <file> <codec> <freq> <seconds> <metadata-args...>
# codec: flac24 | flac16 | flac24hi | mp3 | opus | wma
track() {
  local dir=$1 file=$2 codec=$3 freq=$4 secs=$5
  shift 5
  local meta=() kv
  for kv in "$@"; do meta+=(-metadata "$kv"); done
  local src="sine=frequency=$freq:duration=$secs:sample_rate=44100"
  local codec_args ext
  case $codec in
    flac24) ext=flac; codec_args=(-c:a flac -sample_fmt s32 -bits_per_raw_sample 24) ;;
    flac24hi) ext=flac; codec_args=(-c:a flac -sample_fmt s32 -bits_per_raw_sample 24 -ar 96000) ;;
    flac16) ext=flac; codec_args=(-c:a flac -sample_fmt s16) ;;
    mp3) ext=mp3; codec_args=(-c:a libmp3lame -b:a 128k -id3v2_version 3) ;;
    opus) ext=opus; codec_args=(-c:a libopus -b:a 64k -ar 48000) ;;
    wma) ext=wma; codec_args=(-c:a wmav2 -b:a 96k) ;;
    *) die "unknown codec $codec" ;;
  esac
  mkdir -p "$dir"
  ffmpeg -nostdin -loglevel error -y -f lavfi -i "$src" -af "volume=0.4" \
    "${codec_args[@]}" "${meta[@]}" "$dir/$file.$ext"
}

# album <library-dir> <artist> <album> <year> <genre> <codec> <count> <base-freq> <replaygain:yes|no>
album() {
  local lib=$1 artist=$2 name=$3 year=$4 genre=$5 codec=$6 count=$7 base=$8 rg=$9
  local dir="$lib/$artist/$name ($year)" n secs meta
  for ((n = 1; n <= count; n++)); do
    secs=$((2 + (n % 4))) # 2..5 seconds
    meta=("title=$name Track $n" "artist=$artist" "album_artist=$artist"
      "album=$name" "track=$n/$count" "date=$year" "genre=$genre" "disc=1/1")
    # A tag beyond genre, so rules on other tags can be tested.
    case $genre in
      Jazz) meta+=("mood=Calm") ;;
      Pop) meta+=("mood=Upbeat") ;;
    esac
    if [[ $rg == yes ]]; then
      meta+=("replaygain_track_gain=-$((n + 2)).50 dB" "replaygain_track_peak=0.9$n"
        "replaygain_album_gain=-6.20 dB" "replaygain_album_peak=0.990000")
    fi
    track "$dir" "$(printf '%02d' "$n") - Track $n" "$codec" $((base + n * 55)) "$secs" "${meta[@]}"
  done
}

# gapless_album <library-dir>: one continuous 440 Hz tone cut into five
# sample-accurate FLAC segments of 3 s each, so playing them back to back must
# produce an unbroken tone.
gapless_album() {
  local lib=$1 artist="Continuum Ensemble" name="Unbroken Line" year=2019 genre=Electronic
  local dir="$lib/$artist/$name ($year)" n start end rate=44100 seg=$((44100 * 3))
  mkdir -p "$dir"
  for n in 1 2 3 4 5; do
    start=$(((n - 1) * seg))
    end=$((n * seg))
    ffmpeg -nostdin -loglevel error -y -f lavfi \
      -i "sine=frequency=440:duration=15:sample_rate=$rate" \
      -af "volume=0.4,atrim=start_sample=$start:end_sample=$end,asetpts=PTS-STARTPTS" \
      -c:a flac -sample_fmt s16 \
      -metadata "title=Segment $n" -metadata "artist=$artist" -metadata "album_artist=$artist" \
      -metadata "album=$name" -metadata "track=$n/5" -metadata "date=$year" \
      -metadata "genre=$genre" -metadata "disc=1/1" \
      "$dir/$(printf '%02d' "$n") - Segment $n.flac"
  done
}

generate_library() {
  if [[ -f $STAMP ]]; then
    log "library cached in $MUSIC"
    return
  fi
  log "generating test library with ffmpeg (about 40 tracks)"
  rm -rf "$MUSIC"
  local main="$MUSIC/main" archive="$MUSIC/archive"
  mkdir -p "$main" "$archive"

  # Library "Main": 4 albums.
  album "$main" "Blue Hour Quartet" "Midnight Sines" 1974 Jazz flac24 5 220 yes
  album "$main" "Kind of Sine" "Modal Studies" 1971 Jazz flac16 5 330 no
  gapless_album "$main"
  album "$main" "Northern Choir" "Opus Magnum" 2012 Classical opus 5 262 yes

  # Library "Archive": 4 albums.
  album "$archive" "Radio Waves" "Hit Parade" 1988 Pop mp3 5 523 yes
  album "$archive" "Dusty Grooves" "Seven Nine" 1979 Funk mp3 5 392 no
  album "$archive" "Hi-Res Drift" "Slow Ocean" 2021 Ambient flac24hi 5 110 no
  # Four FLAC tracks plus one WMA file. Symphonia has no ASF/WMA decoder, so
  # the player has to fall back to server transcoding for the .wma track.
  album "$archive" "Misc Formats" "Odd One Out" 2005 Experimental flac16 4 700 no
  track "$archive/Misc Formats/Odd One Out (2005)" "05 - Track 5" wma 880 3 \
    "title=Odd One Out Track 5" "artist=Misc Formats" "album_artist=Misc Formats" \
    "album=Odd One Out" "track=5/5" "date=2005" "genre=Experimental" "disc=1/1"

  # Synced lyrics next to the first Hit Parade track.
  cat >"$archive/Radio Waves/Hit Parade (1988)/01 - Track 1.lrc" <<'LRC'
[ar:Radio Waves]
[ti:Hit Parade Track 1]
[00:00.50]Segue fixture first line
[00:01.20]Segue fixture second line
[00:02.00]Segue fixture third line
LRC

  touch "$STAMP"
  log "generated $(find "$MUSIC" -type f \( -name '*.flac' -o -name '*.mp3' -o -name '*.opus' -o -name '*.wma' \) | wc -l) tracks"
}

# ---------------------------------------------------------------------------
# Container control
# ---------------------------------------------------------------------------

dk() { docker "$@"; }

base_url() {
  local name=$1 addr
  addr=$(dk port "$name" 4533/tcp 2>/dev/null | head -n1) || return 1
  [[ -n $addr ]] || return 1
  printf 'http://127.0.0.1:%s' "${addr##*:}"
}

wait_http() {
  local url=$1
  for _ in $(seq 1 90); do
    if curl -fsS -o /dev/null "$url/ping" 2>/dev/null; then return 0; fi
    sleep 1
  done
  return 1
}

rest() { # rest <url> <endpoint> [extra query]
  curl -fsS "$1/rest/$2?u=$USER_NAME&p=$USER_PASSWORD&v=1.16.1&c=ndp-fixture&f=json${3:+&$3}"
}

print_env() {
  printf 'NDP_NAVIDROME_URL=%s\nNDP_NAVIDROME_USER=%s\nNDP_NAVIDROME_PASSWORD=%s\n' \
    "$1" "$USER_NAME" "$USER_PASSWORD"
}

cmd_up() {
  local version=${PINNED_VERSIONS[0]} port=""
  while (($#)); do
    case $1 in
      --version) version=$2; shift 2 ;;
      --port) port=$2; shift 2 ;;
      *) die "unknown option $1" ;;
    esac
  done
  generate_library

  local name
  name=$(container_name "$version")
  dk rm -f "$name" >/dev/null 2>&1 || true
  log "starting $IMAGE:$version"
  dk run -d --name "$name" \
    --user "$(id -u):$(id -g)" \
    -p "127.0.0.1:${port}:4533" \
    -v "$MUSIC:/music:ro" \
    -e ND_MUSICFOLDER=/music/main \
    -e ND_DATAFOLDER=/tmp/data \
    -e ND_CACHEFOLDER=/tmp/cache \
    -e ND_LOGLEVEL=info \
    -e ND_SCANNER_SCHEDULE=0 \
    -e ND_ENABLEUSEREDITING=true \
    -e ND_SESSIONTIMEOUT=24h \
    --tmpfs /tmp:rw,mode=1777 \
    "$IMAGE:$version" >/dev/null

  local url
  url=$(base_url "$name") || die "container did not publish a port"
  wait_http "$url" || { dk logs "$name" >&2; die "server did not start"; }

  # First-user setup. Navidrome accepts the first POST to /auth/createAdmin on
  # an empty database and answers with a JWT.
  log "creating admin user"
  local resp token
  resp=$(curl -sS -X POST "$url/auth/createAdmin" -H 'Content-Type: application/json' \
    -d "{\"username\":\"$USER_NAME\",\"password\":\"$USER_PASSWORD\"}")
  token=$(jq -r '.token // empty' <<<"$resp")
  [[ -n $token ]] || die "createAdmin failed: $resp"

  # Add the second library through the native API.
  log "adding the second library"
  local libs lib_id
  libs=$(curl -fsS "$url/api/library" -H "X-ND-Authorization: Bearer $token")
  if ! jq -e '.[] | select(.path == "/music/archive")' <<<"$libs" >/dev/null; then
    resp=$(curl -sS -X POST "$url/api/library" -H "X-ND-Authorization: Bearer $token" \
      -H 'Content-Type: application/json' \
      -d '{"name":"Archive","path":"/music/archive"}')
    lib_id=$(jq -r '.id // empty' <<<"$resp")
    if [[ -z $lib_id ]]; then
      log "could not add the second library ($resp); continuing with one library"
    fi
  fi

  log "scanning"
  rest "$url" startScan "fullScan=true" >/dev/null
  local status=true
  for _ in $(seq 1 180); do
    status=$(rest "$url" getScanStatus | jq -r '.["subsonic-response"].scanStatus.scanning')
    [[ $status == false ]] && break
    sleep 1
  done
  [[ $status == false ]] || die "scan did not finish"
  local songs
  songs=$(rest "$url" getScanStatus | jq -r '.["subsonic-response"].scanStatus.count')
  log "scan finished: $songs files indexed"

  print_env "$url"
}

cmd_env() {
  local version=${PINNED_VERSIONS[0]}
  while (($#)); do
    case $1 in
      --version) version=$2; shift 2 ;;
      *) die "unknown option $1" ;;
    esac
  done
  local url
  url=$(base_url "$(container_name "$version")") || die "fixture $version is not running (use: up --version $version)"
  print_env "$url"
}

cmd_down() {
  local version=""
  while (($#)); do
    case $1 in
      --version) version=$2; shift 2 ;;
      *) die "unknown option $1" ;;
    esac
  done
  if [[ -n $version ]]; then
    dk rm -f "$(container_name "$version")" >/dev/null 2>&1 || true
    log "stopped $version"
  else
    local v
    for v in "${PINNED_VERSIONS[@]}"; do
      dk rm -f "$(container_name "$v")" >/dev/null 2>&1 || true
    done
    log "stopped all fixtures"
  fi
}

case ${1:-} in
  versions) printf '%s\n' "${PINNED_VERSIONS[@]}" | jq -R . | jq -sc . ;;
  up) shift; cmd_up "$@" ;;
  down) shift; cmd_down "$@" ;;
  env) shift; cmd_env "$@" ;;
  *) die "usage: $0 [up|down|env|versions] [--version X]" ;;
esac
