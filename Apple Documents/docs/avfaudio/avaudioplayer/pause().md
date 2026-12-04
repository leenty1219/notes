---
title: "pause()"
path: /documentation/avfaudio/avaudioplayer/pause()
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/pause()
kind: method
module: AVFAudio
platforms: "iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# pause()

*Instance Method*

Pauses audio playback.

**Availability:** iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
func pause()
```

## Discussion

Unlike calling [`stop()`](stop().md), pausing playback doesn’t deallocate hardware resources. It leaves the audio ready to resume playback from where it stops.

## See Also

### Controlling playback

- [`prepareToPlay()`](preparetoplay().md) — Prepares the player for audio playback.
- [`play()`](play().md) — Plays audio asynchronously.
- [`play(atTime:)`](play(attime_)~2d696c.md) — Plays audio asynchronously, starting at a specified point in the audio output device’s timeline.
- [`stop()`](stop().md) — Stops playback and undoes the setup the system requires for playback.
- [`isPlaying`](isplaying.md) — A Boolean value that indicates whether the player is currently playing audio.
