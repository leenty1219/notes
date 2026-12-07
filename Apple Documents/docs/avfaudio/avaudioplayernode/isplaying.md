---
title: "isPlaying"
path: /documentation/avfaudio/avaudioplayernode/isplaying
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernode/isplaying
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isPlaying

*Instance Property*

A Boolean value that indicates whether the player is playing.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isPlaying: Bool { get }
```

## See Also

### Controlling playback

- [`prepare(withFrameCount:)`](prepare(withframecount_)~167f5f.md) — Prepares the file regions or buffers you schedule for playback.
- [`playAudio()`](playaudio().md)
- [`playAudio(at:)`](playaudio(at_)~a9a74e.md)
- [`play()`](play().md) — Starts or resumes playback immediately. *(deprecated)*
- [`play(at:)`](play(at_)~73e31b.md) — Starts or resumes playback at a time you specify. *(deprecated)*
- [`pause()`](pause().md) — Pauses the node’s playback.
- [`stop()`](stop().md) — Clears all of the node’s events you schedule and stops playback.
