---
title: "playAudio()"
path: /documentation/avfaudio/avaudioplayernode/playaudio()
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernode/playaudio()
kind: method
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# playAudio()

*Instance Method*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func playAudio() throws
```

## Discussion

Start or resume playback immediately.

equivalent to playAtTime:nil error:&error

## See Also

### Controlling playback

- [`prepare(withFrameCount:)`](prepare(withframecount_)~167f5f.md) — Prepares the file regions or buffers you schedule for playback.
- [`playAudio(at:)`](playaudio(at_)~a9a74e.md)
- [`play()`](play().md) — Starts or resumes playback immediately. *(deprecated)*
- [`play(at:)`](play(at_)~73e31b.md) — Starts or resumes playback at a time you specify. *(deprecated)*
- [`isPlaying`](isplaying.md) — A Boolean value that indicates whether the player is playing.
- [`pause()`](pause().md) — Pauses the node’s playback.
- [`stop()`](stop().md) — Clears all of the node’s events you schedule and stops playback.
