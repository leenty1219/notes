---
title: "isRunning"
path: /documentation/avfaudio/avaudioengine/isrunning
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/isrunning
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isRunning

*Instance Property*

A Boolean value that indicates whether the audio engine is running.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isRunning: Bool { get }
```

## Discussion

The value is [`true`](../../swift/true.md) if the audio engine is in a running state; otherwise, [`false`](../../swift/false.md).

## See Also

### Playing audio

- [`prepare()`](prepare().md) — Prepares the audio engine for starting.
- [`start()`](start().md) — Starts the audio engine.
- [`pause()`](pause().md) — Pauses the audio engine.
- [`stop()`](stop().md) — Stops the audio engine and releases any previously prepared resources.
- [`reset()`](reset().md) — Resets all audio nodes in the audio engine.
- [`withMusicSequence(_:)`](withmusicsequence(__)~5471f8.md) — Provides scoped access to the AVAudioEngine’s MusicSequence
- [`musicSequence`](musicsequence-1z47z.md) *(deprecated)*
