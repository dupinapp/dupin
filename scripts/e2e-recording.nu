export def record [out: path, scenario: closure] {
    let logs = $out | path join recording
    mkdir $logs
    let movie = $logs | path join launcher-flow.mp4
    let progress = $logs | path join capture.progress
    let errors = $logs | path join capture.stderr
    let published = $out | path join launcher-flow.mp4
    rm --force $published $movie $progress $errors ($logs | path join metadata.json) ($logs | path join ffprobe.stderr)
    let started = date now
    $started | to json | save --force ($logs | path join started.json)
    rm --force ($logs | path join cli-start.json)
    let capture = job spawn {
        let recorder = job id
        let watchdog = job spawn {
            let finished = try { job recv --timeout 10min }
            if $finished == null { try { job kill $recorder } }
        }
        let status = try {
            (generate {|_| {out: (job recv --timeout 10min)} } 0
            | to text
            | ^ffmpeg -stdin -hide_banner -y
                -f avfoundation -framerate 15 -capture_cursor 1 -capture_mouse_clicks 1
                -i 'Capture screen 0:none' -an
                -vf 'scale=1920:1080:force_original_aspect_ratio=decrease:force_divisible_by=2'
                -c:v libx264 -preset veryfast -crf 23 -pix_fmt yuv420p
                -movflags +faststart -map_metadata -1 -progress pipe:1 $movie
                o> $progress e> $errors)
            0
        } catch {|error|
            try { $"exit ($error.exit_code? | default 'n/a'): ($error.msg)" | save --append $errors }
            $error.exit_code? | default 1
        }
        try { true | job send $watchdog }
        $status | job send 0 --tag 1
    }
    mut ready = false
    let scenario_error = try {
        wait-for-frame $progress
        $ready = true
        do $scenario
        null
    } catch {|error|
        $error
    }
    let scenario_end = ((date now) - $started) / 1sec
    let recording_error = try {
        let status = finish-capture $capture $progress $scenario_end $ready
        if $status != 0 { error make {msg: 'Screen recording failed; see recording/capture.stderr'} }
        let result = ^ffprobe -v error -select_streams v:0 -show_entries stream=codec_name,nb_frames:format=duration -of json $movie | complete
        $result.stderr | save --force ($logs | path join ffprobe.stderr)
        if $result.exit_code != 0 { error make {msg: 'Could not inspect the recording; see recording/ffprobe.stderr'} }
        let cli_start = if ($logs | path join cli-start.json | path exists) { open ($logs | path join cli-start.json) } else { null }
        let metadata = $result.stdout | from json | upsert coverage {scenario_end_seconds: $scenario_end, cli_start_seconds: $cli_start}
        $metadata | to json | save --force ($logs | path join metadata.json)
        let video = $metadata.streams | first
        if $video.codec_name != h264 or ($video.nb_frames | into int) < 600 or ($metadata.format.duration | into float) < 40 {
            error make {
                msg: 'Recording is too short or not H.264; see recording/metadata.json'
            }
        }
        let duration = $metadata.format.duration | into float
        if $scenario_end > $duration or ($cli_start != null and $cli_start > ($duration - 5)) {
            error make {
                msg: 'Recording does not cover the complete scenario; see recording/metadata.json'
            }
        }
        mv $movie $published
        null
    } catch {|error| $error }
    if $scenario_error != null {
        if $recording_error != null { print --stderr $recording_error.msg }
        error make $scenario_error
    }
    if $recording_error != null { error make $recording_error }
}

def finish-capture [
    capture: int
    progress: path
    scenario_end: float
    started: bool
] {
    let through = ([
        40
        ($scenario_end + 5)
    ] | math max) * 1_000_000
    for _ in 1..240 {
        let status = try { job recv --tag 1 --timeout 250ms }
        if $status != null { return $status }
        if not $started { break }
        let covered = try {
            open --raw $progress
            | parse --regex '(?ms)^frame=(?<frames>\d+)$.*?^out_time_us=(?<time>\d+)$'
            | any {|sample| ($sample.frames | into int) >= 600 and ($sample.time | into int) >= $through }
        } catch { false }
        if $covered { break }
    }
    try {
        'q' | job send $capture
    }
    try {
        job recv --tag 1 --timeout 15sec
    } catch {
        try { job kill $capture }
        try {
            job recv --tag 1 --timeout 5sec | ignore
        } catch {
            error make {
                msg: 'Could not confirm recording stopped; see recording/capture.stderr'
            }
        }
        error make {msg: 'Screen recording did not stop; see recording/capture.stderr'}
    }
}

def wait-for-frame [progress: path] {
    for _ in 1..150 {
        if ($progress | path exists) and ((open --raw $progress) =~ '(?m)^frame=[1-9]') { return }
        sleep 100ms
    }
    error make {
        msg: 'Recording did not produce its first frame; see recording/capture.stderr'
    }
}
