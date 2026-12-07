---
title: "pause()"
path: /documentation/avfaudio/avaudioengine/pause()
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/pause()
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# pause()

*Instance Method*

Pauses the audio engine.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func pause()
```

## Discussion

This method stops the audio engine and the audio hardware, but doesn’t deallocate the resources for the [`prepare()`](prepare().md) method. When your app doesn’t need to play audio, consider pausing or stopping the engine to minimize power consumption.

You resume the audio engine by invoking [`start()`](start().md).

## See Also

### Playing audio

- [`prepare()`](prepare().md) — Prepares the audio engine for starting.
- [`start()`](start().md) — Starts the audio engine.
- [`isRunning`](isrunning.md) — A Boolean value that indicates whether the audio engine is running.
- [`stop()`](stop().md) — Stops the audio engine and releases any previously prepared resources.
- [`reset()`](reset().md) — Resets all audio nodes in the audio engine.
- [`withMusicSequence(_:)`](withmusicsequence(__)~5471f8.md) — Provides scoped access to the AVAudioEngine’s MusicSequence
- [`musicSequence`](musicsequence-1z47z.md) *(deprecated)*
