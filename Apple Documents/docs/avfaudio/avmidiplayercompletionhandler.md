---
title: "AVMIDIPlayerCompletionHandler"
path: /documentation/avfaudio/avmidiplayercompletionhandler
url: https://developer.apple.com/documentation/avfaudio/avmidiplayercompletionhandler
kind: typealias
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVMIDIPlayerCompletionHandler

*Type Alias*

A callback the system invokes when MIDI playback completes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias AVMIDIPlayerCompletionHandler = () -> Void
```

## See Also

### Controlling playback

- [`prepareToPlay()`](avmidiplayer/preparetoplay().md) — Prepares the player to play the sequence by prerolling all events.
- [`play(_:)`](avmidiplayer/play(__)~cda039.md) — Plays the MIDI sequence.
- [`stop()`](avmidiplayer/stop().md) — Stops playing the sequence.
- [`isPlaying`](avmidiplayer/isplaying.md) — A Boolean value that indicates whether the sequence is playing.
