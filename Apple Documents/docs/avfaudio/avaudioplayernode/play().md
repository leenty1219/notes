---
title: "play()"
path: /documentation/avfaudio/avaudioplayernode/play()
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernode/play()
kind: method
module: AVFAudio
platforms: "iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# play()

*Instance Method*

Starts or resumes playback immediately.

**Availability:** iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
func play()
```

## Discussion

This is equivalent to [`play(at:)`](play(at_)~73e31b.md) with a value of `nil`.

## See Also

### Controlling playback

- [`prepare(withFrameCount:)`](prepare(withframecount_)~167f5f.md) — Prepares the file regions or buffers you schedule for playback.
- [`playAudio()`](playaudio().md)
- [`playAudio(at:)`](playaudio(at_)~a9a74e.md)
- [`play(at:)`](play(at_)~73e31b.md) — Starts or resumes playback at a time you specify. *(deprecated)*
- [`isPlaying`](isplaying.md) — A Boolean value that indicates whether the player is playing.
- [`pause()`](pause().md) — Pauses the node’s playback.
- [`stop()`](stop().md) — Clears all of the node’s events you schedule and stops playback.
