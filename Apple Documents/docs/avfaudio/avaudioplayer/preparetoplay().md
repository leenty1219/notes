---
title: "prepareToPlay()"
path: /documentation/avfaudio/avaudioplayer/preparetoplay()
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/preparetoplay()
kind: method
module: AVFAudio
platforms: "iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# prepareToPlay()

*Instance Method*

Prepares the player for audio playback.

**Availability:** iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
func prepareToPlay() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the system successfully prepares the player; otherwise, [`false`](../../swift/false.md).

## Discussion

Calling this method preloads audio buffers and acquires the audio hardware necessary for playback. This method activates the audio session, so pass [`false`](../../swift/false.md) to [`setActive:error:`](../avaudiosession/setactive_error_~38b1d9.md) if immediate playback isn’t necessary. For example, when using the category option [`duckOthers`](../avaudiosession/categoryoptions-swift.struct/duckothers.md), this method lowers the audio outside of the app.

The system calls this method when using the method [`play()`](play().md), but calling it in advance minimizes the delay between calling `play()` and the start of sound output.

Calling [`stop()`](stop().md), or allowing a sound to finish playing, undoes this setup.

## See Also

### Controlling playback

- [`play()`](play().md) — Plays audio asynchronously.
- [`play(atTime:)`](play(attime_)~2d696c.md) — Plays audio asynchronously, starting at a specified point in the audio output device’s timeline.
- [`pause()`](pause().md) — Pauses audio playback.
- [`stop()`](stop().md) — Stops playback and undoes the setup the system requires for playback.
- [`isPlaying`](isplaying.md) — A Boolean value that indicates whether the player is currently playing audio.
