---
title: "stop()"
path: /documentation/avfaudio/avaudioengine/stop()
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/stop()
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# stop()

*Instance Method*

Stops the audio engine and releases any previously prepared resources.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func stop()
```

## Discussion

This method stops the audio engine and the audio hardware, and releases any allocated resources for the [`prepare()`](prepare().md) method. When your app doesn’t need to play audio, consider pausing or stopping the engine to minimize power consumption.

## See Also

### Playing audio

- [`prepare()`](prepare().md) — Prepares the audio engine for starting.
- [`start()`](start().md) — Starts the audio engine.
- [`isRunning`](isrunning.md) — A Boolean value that indicates whether the audio engine is running.
- [`pause()`](pause().md) — Pauses the audio engine.
- [`reset()`](reset().md) — Resets all audio nodes in the audio engine.
- [`withMusicSequence(_:)`](withmusicsequence(__)~5471f8.md) — Provides scoped access to the AVAudioEngine’s MusicSequence
- [`musicSequence`](musicsequence-1z47z.md) *(deprecated)*
