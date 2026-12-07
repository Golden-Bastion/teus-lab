#!/bin/zsh
zparseopts -D -E -- nd=flag_nd -no-download=flag_nd

OWNER="Golden-Bastion"
REPO="teus-lab"

JOBID="$1"
NO_DOWNLOAD=0
(( $#flag_nd )) && NO_DOWNLOAD=1
VERSION_SUFFIX="$(date +%H%M)"

bounce() {
  local tick=$1 width=${2:-30} block=5
  local span=$(( width - block ))
  local period=$(( span * 2 ))
  local pos=$(( tick % period ))
  (( pos > span )) && pos=$(( period - pos ))
  local right=$(( span - pos ))
  printf "\r[%s%s%s]" "${(l:pos:: :)}" "${(l:block::=:)}" "${(l:right:: :)}" >&2
}

spinner_start() {
  (
    local i=0
    while true; do
      bounce $i
      (( i++ ))
      sleep 0.05
    done
  ) &
  SPIN_PID=$!
}

spinner_stop() {
  kill $SPIN_PID 2>/dev/null
  wait $SPIN_PID 2>/dev/null
  printf "\r\033[K" >&2   # erase the bar
}

get_run_id () {
    local prev new
    spinner_start
    prev=$(gh run list --workflow=android-build.yml --event=workflow_dispatch \
        --limit 1 --json databaseId --jq '.[0].databaseId')
    gh workflow run android-build.yml \
        --field "action=build" \
        --field "source=main" \
        --field "target=aarch64" \
        --field "version_suffix=$VERSION_SUFFIX" >/dev/null || return 1
    for i in {1..12}; do
        new=$(gh run list --workflow=android-build.yml --event=workflow_dispatch \
            --limit 1 --json databaseId --jq '.[0].databaseId')
        [[ -n "$new" && "$new" != "$prev" ]] && { echo $new; spinner_stop; return 0; }
    done
    return 1
}

get_job_id () {
    local id
    for i in {1..12}; do
        spinner_start
        id=$(gh run view "$1" --json jobs \
            --jq '.jobs[] | select(.name | test("Android APK")) | .databaseId')
        [[ -n "$id" ]] && { echo $id; spinner_stop; return 0; }
    done
    return 1
}

### Prepare Job/Run id ###
if [[ ! $JOBID == <-> ]]; then  # <-> matches any int in zsh
    print "Getting run id..."
    RUNID=$(get_run_id) || { echo "no run id"; exit 1; }
    printf "Run id: %s\n" "$RUNID"
    sleep 2
    print "Getting job id..."
    JOBID=$(get_job_id $RUNID) || { echo "no job id"; exit 1; }
    printf "Job id: %s\n" "$JOBID"
elif (( ${#JOBID} == 11 )); then  # run id was given instead
    print "Getting job id..."
    JOBID=$(get_job_id $JOBID) || { echo "no job id"; exit 1; }
    printf "Job id: %s\n" "$JOBID"
fi

### Check job completion status ###
spinner_start
while (true); do
    JobResult="$(gh run view --job $JOBID --json status,conclusion)"
    E="$(echo $JobResult | jq -r .status)"
    if [[ "$E" == "in_progress" || "$E" == "queued" || "$E" == "" ]]; then
        continue
    else
        printf "\n%s\n" "job $E"
        termux-notification -c "$E" -t "Job $JOBID"
        spinner_stop
        break
    fi
done

### Check job success ###
R="$(echo $JobResult | jq -r .conclusion)"
printf "%s\n" "result: $R"

[[ "$R" == "failure" ]] && echo "aborting." && termux-notification -c "job failed; aborting." -t "Job $JOBID" && exit 1

### Download ###
[[ $NO_DOWNLOAD -eq 1 ]] && echo "skipping download" && exit 0

termux-notification -c "Downloading..." -t "Job $JOBID"
artifact=$(gh run view --job $JOBID --log |
    awk '/Upload Android APK artifact/ && /Artifact download URL/ {
        url = $12
        sub(/\/$/, "", url)
        split(url, parts, "/")
        print parts[length(parts)]
    }')
url=repos/$OWNER/$REPO/actions/artifacts/$artifact
resp=$(gh api $url)
name=$(jq -r .name <<< "$resp" | sed "s/.apk/-$VERSION_SUFFIX.apk/")
curl -fL -H "Authorization: Bearer $(gh auth token)" -H "Accept: application/vnd.github+json" https://api.github.com/$url/zip -o $name && termux-notification -c "Downloaded \"$name\"" -t "Job $JOBID" && mv $name ~/downloads/ && print "saved -> ~/downloads/$name\nDownloaded the artifact: $name ($artifact)" && exit 0
# failure case ↓
termux-notification -c "Failed to download artifact" -t "Job $JOBID" && exit 1
