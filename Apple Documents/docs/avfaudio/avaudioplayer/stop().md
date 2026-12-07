---
title: "stop()"
path: /documentation/avfaudio/avaudioplayer/stop()
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/stop()
kind: method
module: AVFAudio
platforms: "iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# stop()

*Instance Method*

Stops playback and undoes the setup the system requires for playback.

**Availability:** iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
func stop()
```

## Discussion

Calling this method undoes the resource allocation the system performs in [`prepareToPlay()`](preparetoplay().md) or [`play()`](play().md). It doesn’t reset the player’s [`currentTime`](currenttime.md) value to `0`, so playback resumes from where it stops.

## See Also

### Controlling playback

- [`prepareToPlay()`](preparetoplay().md) — Prepares the player for audio playback.
- [`play()`](play().md) — Plays audio asynchronously.
- [`play(atTime:)`](play(attime_)~2d696c.md) — Plays audio asynchronously, starting at a specified point in the audio output device’s timeline.
- [`pause()`](pause().md) — Pauses audio playback.
- [`isPlaying`](isplaying.md) — A Boolean value that indicates whether the player is currently playing audio.
