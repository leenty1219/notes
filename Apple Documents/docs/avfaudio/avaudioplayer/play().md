---
title: "play()"
path: /documentation/avfaudio/avaudioplayer/play()
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/play()
kind: method
module: AVFAudio
platforms: "iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# play()

*Instance Method*

Plays audio asynchronously.

**Availability:** iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
func play() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if playback starts successfully; otherwise, [`false`](../../swift/false.md).

## Discussion

Calling this method implicitly calls [`prepareToPlay()`](preparetoplay().md) if the audio player is unprepared for playback.

## See Also

### Controlling playback

- [`prepareToPlay()`](preparetoplay().md) — Prepares the player for audio playback.
- [`play(atTime:)`](play(attime_)~2d696c.md) — Plays audio asynchronously, starting at a specified point in the audio output device’s timeline.
- [`pause()`](pause().md) — Pauses audio playback.
- [`stop()`](stop().md) — Stops playback and undoes the setup the system requires for playback.
- [`isPlaying`](isplaying.md) — A Boolean value that indicates whether the player is currently playing audio.
