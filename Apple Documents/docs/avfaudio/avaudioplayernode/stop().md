---
title: "stop()"
path: /documentation/avfaudio/avaudioplayernode/stop()
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernode/stop()
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# stop()

*Instance Method*

Clears all of the node’s events you schedule and stops playback.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func stop()
```

## Discussion

Clears all events you schedule, including any events in the middle of playing. It resets the node’s sample time to `0`, and doesn’t proceed until the node starts again through [`play()`](play().md) or [`play(at:)`](play(at_)~73e31b.md).

Pausing or stopping all of the players you connect to an engine doesn’t pause or stop the engine or the underlying hardware. You must explicitly pause or stop the engine for the hardware to stop. When your app doesn’t need to play audio, pause or stop the engine to minimize power consumption.

## See Also

### Controlling playback

- [`prepare(withFrameCount:)`](prepare(withframecount_)~167f5f.md) — Prepares the file regions or buffers you schedule for playback.
- [`playAudio()`](playaudio().md)
- [`playAudio(at:)`](playaudio(at_)~a9a74e.md)
- [`play()`](play().md) — Starts or resumes playback immediately. *(deprecated)*
- [`play(at:)`](play(at_)~73e31b.md) — Starts or resumes playback at a time you specify. *(deprecated)*
- [`isPlaying`](isplaying.md) — A Boolean value that indicates whether the player is playing.
- [`pause()`](pause().md) — Pauses the node’s playback.
