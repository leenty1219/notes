---
title: "prepare(withFrameCount:)"
path: /documentation/avfaudio/avaudioplayernode/prepare(withframecount:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernode/prepare(withframecount:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# prepare(withFrameCount:)

*Instance Method*

Prepares the file regions or buffers you schedule for playback.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func prepare(withFrameCount frameCount: AVAudioFrameCount)
```

## Parameters

- `frameCount`: The number of sample frames of data to prepare.

## See Also

### Controlling playback

- [`playAudio()`](playaudio().md)
- [`playAudio(at:)`](playaudio(at_)~a9a74e.md)
- [`play()`](play().md) — Starts or resumes playback immediately. *(deprecated)*
- [`play(at:)`](play(at_)~73e31b.md) — Starts or resumes playback at a time you specify. *(deprecated)*
- [`isPlaying`](isplaying.md) — A Boolean value that indicates whether the player is playing.
- [`pause()`](pause().md) — Pauses the node’s playback.
- [`stop()`](stop().md) — Clears all of the node’s events you schedule and stops playback.
