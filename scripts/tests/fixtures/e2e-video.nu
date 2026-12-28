#!/usr/bin/env nu

def --wrapped main [...args: string] {
    match ($env.CURRENT_FILE | path basename) {
        ffmpeg => {
            if $env.VIDEO_DELAY == '1' { sleep 500ms }
            if '-stdin' not-in $args or 'Capture screen 0:none' not-in $args or '-t' in $args { exit 21 }
            'capture-started' | save --append $env.VIDEO_TRACE
            print 'frame=1'
            print 'out_time_us=0'
            sleep 500ms
            print 'frame=675'
            print 'out_time_us=45000000'
            if $env.VIDEO_FAILURE == early { exit 27 }
            if (^cat | str trim) != 'q' { exit 25 }
            if not (open --raw $env.VIDEO_TRACE | str contains scenario-ran) { exit 26 }
            if $env.VIDEO_FAILURE == stalled {
                $nu.pid | into string | save ($env.VIDEO_TRACE | path dirname | path join pid)
                sleep 25sec
                exit 28
            }
            'capture-finished' | save --append $env.VIDEO_TRACE
            if $env.VIDEO_FAILURE == capture { exit 22 }
            'fixture mp4' | save ($args | last)
        }
        ffprobe => {
            if not (open --raw $env.VIDEO_TRACE | str contains capture-finished) { exit 23 }
            'inspected' | save --append $env.VIDEO_TRACE
            if $env.VIDEO_FAILURE == inspection { exit 24 }
            {
                streams: [
                    {
                        codec_name: (
                            if $env.VIDEO_FAILURE == codec { 'hevc' } else { 'h264' }
                        )
                        nb_frames: (if $env.VIDEO_FAILURE == frames { '1' } else { '675' })
                    }
                ]
                format: {
                    duration: (if $env.VIDEO_FAILURE == short { '1' } else { '45' })
                }
            } | to json | print
        }
    }
}
