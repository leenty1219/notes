---
title: "isPlaying"
path: /documentation/avfaudio/avaudioplayer/isplaying
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/isplaying
kind: property
module: AVFAudio
platforms: "iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# isPlaying

*Instance Property*

A Boolean value that indicates whether the player is currently playing audio.

**Availability:** iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var isPlaying: Bool { get }
```

## See Also

### Controlling playback

- [`prepareToPlay()`](preparetoplay().md) — Prepares the player for audio playback.
- [`play()`](play().md) — Plays audio asynchronously.
- [`play(atTime:)`](play(attime_)~2d696c.md) — Plays audio asynchronously, starting at a specified point in the audio output device’s timeline.
- [`pause()`](pause().md) — Pauses audio playback.
- [`stop()`](stop().md) — Stops playback and undoes the setup the system requires for playback.
