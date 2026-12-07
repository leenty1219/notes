---
title: "prepare()"
path: /documentation/avfaudio/avaudioengine/prepare()
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/prepare()
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# prepare()

*Instance Method*

Prepares the audio engine for starting.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func prepare()
```

## Discussion

This method preallocates many resources the audio engine requires to start. Use it to responsively start audio input or output.

## See Also

### Playing audio

- [`start()`](start().md) — Starts the audio engine.
- [`isRunning`](isrunning.md) — A Boolean value that indicates whether the audio engine is running.
- [`pause()`](pause().md) — Pauses the audio engine.
- [`stop()`](stop().md) — Stops the audio engine and releases any previously prepared resources.
- [`reset()`](reset().md) — Resets all audio nodes in the audio engine.
- [`withMusicSequence(_:)`](withmusicsequence(__)~5471f8.md) — Provides scoped access to the AVAudioEngine’s MusicSequence
- [`musicSequence`](musicsequence-1z47z.md) *(deprecated)*
