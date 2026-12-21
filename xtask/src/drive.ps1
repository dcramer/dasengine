# Plays in a browser that is already open: presses keys, moves the mouse and takes pictures of the whole page.
param([string]$folder, [string]$steps)
$ErrorActionPreference = 'Stop'
$file = Join-Path $folder 'DevToolsActivePort'
for ($i = 0; $i -lt 100 -and -not (Test-Path $file); $i++) { Start-Sleep -Milliseconds 100 }
$port = (Get-Content $file)[0]
$page = (Invoke-RestMethod "http://127.0.0.1:$port/json/list") | Where-Object { $_.type -eq 'page' } | Select-Object -First 1
$socket = New-Object Net.WebSockets.ClientWebSocket
$none = [Threading.CancellationToken]::None
$socket.ConnectAsync([Uri]$page.webSocketDebuggerUrl, $none).Wait()
$script:number = 0
$buffer = New-Object byte[] 1048576

# The threads of the page, once somebody asked for them.
$script:threads = @()
$script:profiles = 0
function Ask([string]$method, $what, [string]$thread = '') {
    $script:number++
    $ask = @{ id = $script:number; method = $method; params = $what }
    if ($thread) { $ask.sessionId = $thread }
    $text = $ask | ConvertTo-Json -Compress -Depth 6
    $bytes = [Text.Encoding]::UTF8.GetBytes($text)
    $socket.SendAsync((New-Object ArraySegment[byte] (, $bytes)), 'Text', $true, $none).Wait()
    while ($true) {
        $all = New-Object IO.MemoryStream
        do {
            $part = $socket.ReceiveAsync((New-Object ArraySegment[byte] (, $buffer)), $none).Result
            $all.Write($buffer, 0, $part.Count)
        } while (-not $part.EndOfMessage)
        $answer = [Text.Encoding]::UTF8.GetString($all.ToArray())
        if ($answer.StartsWith("{`"id`":$($script:number),")) {
            if ($answer.Contains('"error":')) { throw "$method : $answer" }
            return $answer
        }
        if ($answer -match '"Target.attachedToTarget".*?"sessionId":"([^"]+)"') { $script:threads += $Matches[1] }
    }
}

$script:x = 800; $script:y = 450
function Mouse([string]$type, [string]$button, [int]$held) {
    Ask 'Input.dispatchMouseEvent' @{ type = $type; x = $script:x; y = $script:y; button = $button; buttons = $held; clickCount = 1 } | Out-Null
}
$script:held = 0
$codes = '^(Key[A-Z]|Digit[0-9]|F[0-9]+|Arrow(Up|Down|Left|Right)|Minus|Equal|Bracket(Left|Right)|Space|Enter|Escape|Tab|Backspace|(Shift|Control|Alt)(Left|Right)|Mouse[0-2])$'
# A key or a mouse button that goes down or up.
function Key([bool]$down, [string]$code) {
    if ($code -cnotmatch $codes) { throw "'$code' is no key. Keys are called KeyW, Digit1, Space, ShiftLeft, Mouse0 and so on" }
    if ($code -match '^Mouse') {
        $button = @('left', 'middle', 'right')[[int]$code.Substring(5)]
        $bit = @(1, 4, 2)[[int]$code.Substring(5)]
        $script:held = if ($down) { $script:held -bor $bit } else { $script:held -band -bnot $bit }
        Mouse $(if ($down) { 'mousePressed' } else { 'mouseReleased' }) $button $script:held
        return
    }
    $key = $code -replace '^Key|^Digit', ''
    Ask 'Input.dispatchKeyEvent' @{ type = $(if ($down) { 'keyDown' } else { 'keyUp' }); code = $code; key = $key.ToLower() } | Out-Null
}

# Games ask for the mouse as it is, and then the browser listens to the real one of whoever sits at this computer. Here
# only the steps move it.
$plain = 'if (!window.dasPlain) { window.dasPlain = Element.prototype.requestPointerLock; Element.prototype.requestPointerLock = function () { return window.dasPlain.call(this); } }'
Ask 'Runtime.evaluate' @{ expression = $plain } | Out-Null

# What the loudspeakers would get is also written down, once somebody asks for it. No sound leaves the computer.
$ears = @'
if (!window.dasEar) {
    window.dasEar = { on: false, parts: [], rate: 0 };
    const code = `registerProcessor('das-ear', class extends AudioWorkletProcessor {
        constructor() { super(); this.kept = new Int16Array(8192); this.at = 0; }
        process([[left, right = left]]) {
            for (let i = 0; i < 128; i++) {
                for (const side of [left, right]) this.kept[this.at++] = Math.max(-1, Math.min(1, side ? side[i] : 0)) * 32767;
            }
            if (this.at === 8192) { this.port.postMessage(this.kept.slice()); this.at = 0; }
            return true;
        }
    })`;
    const connect = AudioNode.prototype.connect;
    AudioNode.prototype.connect = function (to, ...more) {
        const made = connect.call(this, to, ...more), context = this.context;
        if (to === context.destination && !window.dasEar.rate) {
            window.dasEar.rate = context.sampleRate;
            context.audioWorklet.addModule(URL.createObjectURL(new Blob([code], { type: 'text/javascript' }))).then(() => {
                const ear = new AudioWorkletNode(context, 'das-ear', { numberOfOutputs: 1 });
                ear.port.onmessage = ({ data }) => { if (window.dasEar.on) window.dasEar.parts.push(data); };
                connect.call(this, ear);
                connect.call(ear, context.destination);
                window.dasEar.tap = () => { const out = context.createMediaStreamDestination(); connect.call(this, out); return out.stream; };
            }, (why) => { window.dasEar.why = String(why); });
        }
        return made;
    };
    window.dasEar.file = () => {
        const { parts, rate } = window.dasEar, size = parts.length * 16384;
        const file = new Uint8Array(44 + size), head = new DataView(file.buffer);
        const word = (at, text) => [...text].forEach((c, i) => head.setUint8(at + i, c.charCodeAt(0)));
        word(0, 'RIFF'); head.setUint32(4, 36 + size, true); word(8, 'WAVEfmt '); head.setUint32(16, 16, true);
        head.setUint16(20, 1, true); head.setUint16(22, 2, true); head.setUint32(24, rate, true);
        head.setUint32(28, rate * 4, true); head.setUint16(32, 4, true); head.setUint16(34, 16, true);
        word(36, 'data'); head.setUint32(40, size, true);
        parts.forEach((part, i) => file.set(new Uint8Array(part.buffer), 44 + i * 16384));
        let text = '';
        for (let i = 0; i < file.length; i += 32768) text += String.fromCharCode(...file.subarray(i, i + 32768));
        return 'wav:' + btoa(text);
    };
}
'@
Ask 'Runtime.evaluate' @{ expression = $ears } | Out-Null

# Records the page as a player sees it, with its sound, in as many pictures as it draws.
$camera = @'
window.dasCamera ??= {
    async start() {
        const stream = await navigator.mediaDevices.getDisplayMedia({ preferCurrentTab: true, audio: false, video: { frameRate: 60, cursor: 'never', width: innerWidth * devicePixelRatio, height: innerHeight * devicePixelRatio } });
        const sound = window.dasEar?.tap?.();
        const all = new MediaStream([...stream.getVideoTracks(), ...(sound?.getAudioTracks() ?? [])]);
        const kinds = ['video/mp4;codecs="avc3.640033,mp4a.40.2"', 'video/webm;codecs="vp9,opus"'];
        const mimeType = kinds.find((kind) => MediaRecorder.isTypeSupported(kind));
        this.parts = [];
        this.recorder = new MediaRecorder(all, { mimeType, videoBitsPerSecond: 60e6, audioBitsPerSecond: 256e3 });
        this.recorder.ondataavailable = ({ data }) => this.parts.push(data);
        this.stream = stream;
        this.recorder.start(1000);
        this.began = performance.now();
        return 'recording:' + mimeType;
    },
    async roll() {
        if (this.recorder?.state === 'paused') { this.recorder.resume(); return 'recording again'; }
        return this.start();
    },
    cut() {
        if (this.recorder?.state !== 'recording') return 'nothing';
        this.recorder.pause();
        return 'paused';
    },
    async stop(name) {
        const recorder = this.recorder;
        await new Promise((then) => { recorder.onstop = then; recorder.stop(); });
        this.stream.getTracks().forEach((track) => track.stop());
        const link = document.createElement('a');
        const end = recorder.mimeType.includes('mp4') ? 'mp4' : 'webm';
        link.download = name + '.' + end;
        link.href = URL.createObjectURL(new Blob(this.parts, { type: recorder.mimeType }));
        link.click();
        return 'saved:' + link.download;
    },
};
'@
Ask 'Runtime.evaluate' @{ expression = $camera } | Out-Null

foreach ($step in $steps.Split(';')) {
    $words = $step.Trim() -split '\s+'
    switch ($words[0]) {
        '' { }
        # Begins before the first picture, for what a page asks before it lets anybody in.
        'early' { }
        'wait' { Start-Sleep -Milliseconds ([int]([double]::Parse($words[1], [Globalization.CultureInfo]::InvariantCulture) * 1000)) }
        'click' { Mouse 'mousePressed' 'left' 1; Mouse 'mouseReleased' 'left' 0 }
        'press' { foreach ($code in $words[1..9]) { if ($code) { Key $true $code; Start-Sleep -Milliseconds 40; Key $false $code } } }
        'down' { foreach ($code in $words[1..9]) { if ($code) { Key $true $code } } }
        'up' { foreach ($code in $words[1..9]) { if ($code) { Key $false $code } } }
        'look' {
            # In small steps, as a hand would.
            for ($i = 0; $i -lt 12; $i++) {
                $script:x += [int]$words[1] / 12; $script:y += [int]$words[2] / 12
                Mouse 'mouseMoved' 'none' $script:held
                Start-Sleep -Milliseconds 8
            }
        }
        'point' { $script:x = [int]$words[1]; $script:y = [int]$words[2]; Mouse 'mouseMoved' 'none' $script:held }
        # Notches of the wheel, where the mouse is. Less than 0 is away from the hand, which comes nearer in most games.
        'wheel' {
            $way = [Math]::Sign([int]$words[1])
            for ($i = 0; $i -lt [Math]::Abs([int]$words[1]); $i++) {
                Ask 'Input.dispatchMouseEvent' @{ type = 'mouseWheel'; x = $script:x; y = $script:y; deltaX = 0; deltaY = 100 * $way } | Out-Null
                Start-Sleep -Milliseconds 60
            }
        }
        'do' {
            $what = ($words[1..400] | Where-Object { $_ }) -join ' '
            # A page may have no such button, as for what only pictures need. Then one is made for this moment.
            $code = "(() => { const at = document.querySelector('[data-do=`"$what`"]'); if (at) return at.click(); const own = document.createElement('button'); own.dataset.do = `"$what`"; own.style.display = 'none'; document.body.append(own); own.click(); own.remove() })()"
            Ask 'Runtime.evaluate' @{ expression = $code; userGesture = $true } | Out-Null
        }
        'fill' {
            $name, $value = $words[1] -split '=', 2
            $code = "(() => { const it = document.querySelector('input[name=`"$name`"], input[data-keep=`"$name`"]'); it.type === 'checkbox' ? it.checked = '$value' === '1' : it.value = '$value'; it.dispatchEvent(new Event('input', { bubbles: true })) })()"
            Ask 'Runtime.evaluate' @{ expression = $code } | Out-Null
        }
        'pad' {
            # A pretend gamepad: everything that is pressed now, such as: pad StickUp LookRight=0.5 PadA. Alone, it lets go of all.
            $what = ($words[1..20] | Where-Object { $_ }) -join ' '
            $code = "(() => {
                const names = 'PadA PadB PadX PadY LeftBumper RightBumper LeftTrigger RightTrigger PadView PadMenu LeftStick RightStick PadUp PadDown PadLeft PadRight'.split(' ');
                const sides = { StickLeft: [0, -1], StickRight: [0, 1], StickUp: [1, -1], StickDown: [1, 1], LookLeft: [2, -1], LookRight: [2, 1], LookUp: [3, -1], LookDown: [3, 1] };
                const pad = { connected: true, axes: [0, 0, 0, 0], buttons: names.map(() => ({ pressed: false, value: 0 })) };
                for (const word of '$what'.split(' ').filter(Boolean)) {
                    const [name, far] = [word.split('=')[0], +(word.split('=')[1] ?? 1)];
                    if (sides[name]) pad.axes[sides[name][0]] = sides[name][1] * far;
                    else if (names.includes(name)) pad.buttons[names.indexOf(name)] = { pressed: far > 0.5, value: far };
                    else throw new Error(name + ' is not on a gamepad');
                }
                const first = !window.dasPad;
                window.dasPad = pad;
                navigator.getGamepads = () => [window.dasPad, null, null, null];
                if (first) window.dispatchEvent(new Event('gamepadconnected'));
            })()"
            $answer = Ask 'Runtime.evaluate' @{ expression = $code }
            if ($answer.Contains('exceptionDetails')) { throw "pad $what : $answer" }
        }
        # One finger. Two numbers: where it is.
        'touch' { Ask 'Input.dispatchTouchEvent' @{ type = 'touchStart'; touchPoints = @(@{ x = [int]$words[1]; y = [int]$words[2] }) } | Out-Null }
        'drag' { Ask 'Input.dispatchTouchEvent' @{ type = 'touchMove'; touchPoints = @(@{ x = [int]$words[1]; y = [int]$words[2] }) } | Out-Null }
        'lift' { Ask 'Input.dispatchTouchEvent' @{ type = 'touchEnd'; touchPoints = @() } | Out-Null }
        # Another page of the same server, such as: go /map
        'go' { Ask 'Page.navigate' @{ url = ([Uri]$page.url).GetLeftPart('Authority') + $words[1] } | Out-Null; Start-Sleep -Seconds 1 }
        'reload' { Ask 'Page.reload' @{} | Out-Null; Start-Sleep -Seconds 1 }
        'tell' {
            # A command for the running game, as in: cargo das edit ... The word me stands for this player.
            $address = ([Uri]$page.url).GetLeftPart('Authority') + '/command'
            $me = (Ask 'Runtime.evaluate' @{ expression = 'document.documentElement.dataset.me' }) -replace '.*"value":"(e[^"]*)".*', '$1'
            $what = ($words[1..40] | Where-Object { $_ } | ForEach-Object { if ($_ -eq 'me') { $me } else { $_ } }) -join ' '
            $told = Invoke-RestMethod -DisableKeepAlive -Uri $address -Method Post -Headers @{ 'X-Das-Tool' = '1' } -Body $what
            Write-Output "told $told"
        }
        # Another tab is in front for so many seconds.
        'away' {
            $long = [double]::Parse($words[1], [Globalization.CultureInfo]::InvariantCulture)
            $other = ((Ask 'Target.createTarget' @{ url = 'about:blank' }) | ConvertFrom-Json).result.targetId
            Start-Sleep -Milliseconds ([int]($long * 1000))
            $hidden = ((Ask 'Runtime.evaluate' @{ expression = 'document.hidden' }) | ConvertFrom-Json).result.result.value
            if (-not $hidden) { throw 'away: the page was still in front. This browser cannot hide it' }
            Ask 'Target.closeTarget' @{ targetId = $other } | Out-Null
            Ask 'Page.bringToFront' @{} | Out-Null
        }
        # Watches for so many seconds what the page is busy with.
        'busy' {
            if (-not $script:threads) {
                Ask 'Target.setAutoAttach' @{ autoAttach = $true; waitForDebuggerOnStart = $false; flatten = $true } | Out-Null
            }
            foreach ($thread in $script:threads) {
                Ask 'Profiler.enable' @{} $thread | Out-Null
                Ask 'Profiler.start' @{} $thread | Out-Null
            }
            Start-Sleep -Milliseconds ([int]([double]::Parse($words[1], [Globalization.CultureInfo]::InvariantCulture) * 1000))
            for ($i = 0; $i -lt $script:threads.Count; $i++) {
                [IO.File]::WriteAllText((Join-Path $folder "busy$($script:profiles).json"), (Ask 'Profiler.stop' @{} $script:threads[$i]))
                Write-Output "busy busy$($script:profiles).json"
                $script:profiles++
            }
        }
        # So many pictures in a row, each so many seconds after the one before: film NAME 8 0.08
        'film' {
            $count = [int]$words[2]
            $gap = [double]::Parse($words[3], [Globalization.CultureInfo]::InvariantCulture) * 1000
            if ($gap -gt 10000) { throw "film: $($words[3]) seconds between two pictures is long. The last number is in seconds, as in: film run 8 0.08" }
            $numbers = "document.querySelector('.das-numbers')?.style.setProperty('visibility', '{0}')"
            Ask 'Runtime.evaluate' @{ expression = ($numbers -f 'hidden') } | Out-Null
            $clock = [Diagnostics.Stopwatch]::StartNew()
            $kept = @()
            for ($i = 0; $i -lt $count; $i++) {
                $left = $i * $gap - $clock.ElapsedMilliseconds
                if ($left -gt 0) { Start-Sleep -Milliseconds ([int]$left) }
                # Smaller, and not as well kept: it has to be quick.
                $clip = @{ x = 0; y = 0; width = 1584; height = 805; scale = 0.4 }
                $kept += , @([int]$clock.ElapsedMilliseconds, (Ask 'Page.captureScreenshot' @{ format = 'png'; clip = $clip; optimizeForSpeed = $true }))
            }
            Ask 'Runtime.evaluate' @{ expression = ($numbers -f 'visible') } | Out-Null
            for ($i = 0; $i -lt $count; $i++) {
                $answer = $kept[$i][1]
                $start = $answer.IndexOf('"data":"') + 8
                $data = $answer.Substring($start, $answer.IndexOf('"', $start) - $start)
                [IO.File]::WriteAllBytes((Join-Path $folder "$($words[1]).$i.png"), [Convert]::FromBase64String($data))
            }
            Write-Output "film $($words[1]) $count $(($kept | ForEach-Object { $_[0] }) -join ',')"
        }
        # Follows the eye of the player from picture to picture, until: watched NAME
        'watch' { Ask 'Runtime.evaluate' @{ expression = 'window.dasTrace = []' } | Out-Null }
        'watched' {
            # The page hears of the last ones once a second.
            Start-Sleep -Milliseconds 1100
            $code = '(() => { const all = window.dasTrace ?? []; window.dasTrace = null; return "trace:" + all.flatMap((part) => [...part]).join(" ") })()'
            $answer = Ask 'Runtime.evaluate' @{ expression = $code; returnByValue = $true }
            $start = $answer.IndexOf('"trace:') + 7
            [IO.File]::WriteAllText((Join-Path $folder "$($words[1]).trace"), $answer.Substring($start, $answer.IndexOf('"', $start) - $start))
            Write-Output "watched $($words[1])"
        }
        # From now on, until: heard NAME
        'listen' { Ask 'Runtime.evaluate' @{ expression = 'window.dasEar.parts = []; window.dasEar.on = true' } | Out-Null }
        'heard' {
            $code = 'window.dasEar.on = false; window.dasEar.parts.length ? window.dasEar.file() : "none " + (window.dasEar.why ?? "")'
            $answer = Ask 'Runtime.evaluate' @{ expression = $code; returnByValue = $true }
            $start = $answer.IndexOf('"wav:') + 5
            if ($start -lt 5) { throw "heard: nothing was written down. Write listen before it, and click before that: a page has no sound until then. $answer" }
            $data = $answer.Substring($start, $answer.IndexOf('"', $start) - $start)
            [IO.File]::WriteAllBytes((Join-Path $folder "$($words[1]).wav"), [Convert]::FromBase64String($data))
            Write-Output "heard $($words[1])"
        }
        # Only the picture, without anything that the page lays over it: bare, and shown again: bare off
        'bare' {
            $code = "(() => { document.getElementById('das-bare')?.remove(); if ('$($words[1])' === 'off') return; const it = document.createElement('style'); it.id = 'das-bare'; it.textContent = '* { visibility: hidden !important } canvas { visibility: visible !important }'; document.head.append(it); })()"
            Ask 'Runtime.evaluate' @{ expression = $code } | Out-Null
        }
        # Runs a file of JavaScript in the page, which may play by itself: script path/to/player.js
        'script' {
            $code = [IO.File]::ReadAllText((Join-Path $folder (Split-Path $words[1] -Leaf)))
            $answer = Ask 'Runtime.evaluate' @{ expression = $code; userGesture = $true }
            if ($answer.Contains('"exceptionDetails"')) { throw "script: $($words[1]) failed. $answer" }
        }
        # The window gets another size, as when a player pulls at its edge: size 1200 800
        'size' {
            $window = ((Ask 'Browser.getWindowForTarget' @{}) | ConvertFrom-Json).result.windowId
            Ask 'Browser.setWindowBounds' @{ windowId = $window; bounds = @{ width = [int]$words[1]; height = [int]$words[2] } } | Out-Null
        }
        # From now on, until: recorded NAME. Picture and sound in one file.
        'record' {
            Ask 'Page.setDownloadBehavior' @{ behavior = 'allow'; downloadPath = $folder } | Out-Null
            $answer = Ask 'Runtime.evaluate' @{ expression = 'window.dasCamera.start()'; awaitPromise = $true; userGesture = $true; returnByValue = $true }
            if (-not $answer.Contains('"recording:')) { throw "record: the browser gives no recording. $answer" }
        }
        # The same with cuts: roll starts or goes on, and cut leaves out what happens until the next roll.
        'roll' {
            Ask 'Page.setDownloadBehavior' @{ behavior = 'allow'; downloadPath = $folder } | Out-Null
            $answer = Ask 'Runtime.evaluate' @{ expression = 'window.dasCamera.roll()'; awaitPromise = $true; userGesture = $true; returnByValue = $true }
            if (-not $answer.Contains('"recording')) { throw "roll: the browser gives no recording. $answer" }
        }
        'cut' {
            $answer = Ask 'Runtime.evaluate' @{ expression = 'window.dasCamera.cut()'; returnByValue = $true }
            if (-not $answer.Contains('"paused')) { throw "cut: nothing is being recorded. Write roll before it. $answer" }
        }
        # Words over the picture for some seconds: title 3 A station in the rings of Saturn
        'title' {
            $said = ConvertTo-Json ($words[2..400] -join ' ')
            $code = "(() => { const it = document.createElement('div'); it.className = 'das-title'; it.textContent = $said; it.style.cssText = 'position:fixed;left:0;right:0;bottom:13%;z-index:9999;text-align:center;color:#fff;font:300 2.6vw system-ui,sans-serif;letter-spacing:.06em;text-shadow:0 0 .6em #000;visibility:visible!important;pointer-events:none'; document.body.append(it); const time = $($words[1]) * 1000; it.animate([{opacity:0},{opacity:1,offset:.15},{opacity:1,offset:.85},{opacity:0}], time).onfinish = () => it.remove(); return 'titled'; })()"
            $answer = Ask 'Runtime.evaluate' @{ expression = $code; returnByValue = $true }
            if (-not $answer.Contains('"titled"')) { throw "title: write the seconds and then the words, such as: title 3 Hello. $answer" }
        }
        'recorded' {
            $answer = Ask 'Runtime.evaluate' @{ expression = "window.dasCamera.stop('$($words[1])')"; awaitPromise = $true; userGesture = $true; returnByValue = $true }
            if ($answer -notmatch '"saved:([^"]+)"') { throw "recorded: nothing was recorded. Write record before it. $answer" }
            $to = Join-Path $folder $Matches[1]
            for ($i = 0; $i -lt 300 -and -not (Test-Path $to); $i++) { Start-Sleep -Milliseconds 100 }
            if (-not (Test-Path $to)) { throw "recorded: $to did not arrive" }
            Write-Output "recorded $($Matches[1])"
        }
        'shot' {
            $answer = Ask 'Page.captureScreenshot' @{ format = 'png' }
            $start = $answer.IndexOf('"data":"') + 8
            $data = $answer.Substring($start, $answer.IndexOf('"', $start) - $start)
            [IO.File]::WriteAllBytes((Join-Path $folder "$($words[1]).png"), [Convert]::FromBase64String($data))
            Write-Output "shot $($words[1])"
            # What the page says about its speed at that moment, if F3 shows it.
            $code = '"took:" + (document.querySelector(".das-numbers")?.textContent ?? "").replaceAll("\n", " | ")'
            $answer = Ask 'Runtime.evaluate' @{ expression = $code; returnByValue = $true }
            $start = $answer.IndexOf('"took:') + 6
            Write-Output "took $($words[1]) $($answer.Substring($start, $answer.IndexOf('"', $start) - $start))"
        }
        default { throw "'$($words[0])' is no step. There is: early, wait, click, press, down, up, look, point, do, fill, pad, touch, drag, lift, go, reload, tell, away, busy, film, watch, watched, listen, heard, size, bare, script, record, roll, cut, title, recorded, shot" }
    }
}
