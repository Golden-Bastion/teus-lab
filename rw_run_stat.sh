#!/bin/zsh
zparseopts -D -E -- nd=flag_nd -no-download=flag_nd

OWNER="Golden-Bastion"
REPO="teus-lab"

JOBID="$1"
NO_DOWNLOAD=0
(( $#flag_nd )) && NO_DOWNLOAD=1
VERSION_SUFFIX="$(date +%H%M)"

get_run_id () {
    local prev new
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
        [[ -n "$new" && "$new" != "$prev" ]] && { echo $new; return 0; }
        printf "." >&2
        sleep 3
    done
    return 1
}

get_job_id () {
    local id
    for i in {1..12}; do
        id=$(gh run view "$1" --json jobs \
            --jq '.jobs[] | select(.name | test("Android aarch64")) | .databaseId')
        [[ -n "$id" ]] && { echo $id; return 0; }
        printf "." >&2
        sleep 5
    done
    return 1
}

### Prepare Job/Run id ###
if [[ ! $JOBID == <-> ]]; then  # <-> matches any int in zsh
    printf "Getting run id"
    RUNID=$(get_run_id) || { echo "no run id"; exit 1; }
    printf " %s" "$RUNID"
    sleep 5
    printf "\nGetting job id"
    JOBID=$(get_job_id $RUNID) || { echo "no job id"; exit 1; }
    printf " %s\n" "$JOBID"
elif (( ${#JOBID} == 11 )); then  # run id was given instead
    printf "Getting job id"
    JOBID=$(get_job_id $JOBID) || { echo "no job id"; exit 1; }
    printf " %s\n" "$JOBID"
fi

### Check job completion status ###
while (true); do
    E="$(gh run view --job $JOBID --json status | cut -d\" -f 4)"
    if [[ "$E" == "in_progress" || "$E" == "queued" || "$E" == "" ]]; then
        printf "."
        sleep 5
    else
        printf "\n%s\n" "job $E"
        termux-notification -c "$E" -t "Job $JOBID"
        break
    fi
done

### Check job success ###
R="$(gh run view --job $JOBID --json conclusion --jq .conclusion)"
printf "%s\n" "result: $R"

[[ "$R" == "failure" ]] && echo "aborting." && termux-notification -c "job failed; aborting." -t "Job $JOBID" && exit 1

### Download ###
[[ $NO_DOWNLOAD -eq 1 ]] && echo "skipping download" && exit 0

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
curl -fL -H "Authorization: Bearer $(gh auth token)" -H "Accept: application/vnd.github+json" https://api.github.com/$url/zip -o $name && termux-notification -c "Downloaded \"$name\"" -t 'GH Artifact' && mv $name ~/downloads/ && print "saved -> ~/downloads/$name\nDownloaded the artifact: $name ($artifact)" && exit 0
# failure case ↓
termux-notification -c "Failed to download" -t 'GH Actions' && exit 1
