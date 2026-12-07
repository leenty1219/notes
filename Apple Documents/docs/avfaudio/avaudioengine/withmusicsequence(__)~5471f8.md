---
title: "withMusicSequence(_:)"
path: /documentation/avfaudio/avaudioengine/withmusicsequence(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/withmusicsequence(_:)
kind: method
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# withMusicSequence(_:)

*Instance Method*

Provides scoped access to the AVAudioEngine’s MusicSequence

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
func withMusicSequence<R, E>(_ body: (borrowing MusicSequence?) throws(E) -> R) throws(E) -> R where E : Error
```

## Parameters

- `body`: A closure that receives a MusicSequence

## Return Value

The value returned by the closure

## Discussion

This method provides thread-safe, scoped access to the MusicSequence. The MusicSequence reference is only valid within the closure and must not be retained or accessed outside of it.

> **Throws**
>
> Rethrows any error thrown by the closure

## See Also

### Playing audio

- [`prepare()`](prepare().md) — Prepares the audio engine for starting.
- [`start()`](start().md) — Starts the audio engine.
- [`isRunning`](isrunning.md) — A Boolean value that indicates whether the audio engine is running.
- [`pause()`](pause().md) — Pauses the audio engine.
- [`stop()`](stop().md) — Stops the audio engine and releases any previously prepared resources.
- [`reset()`](reset().md) — Resets all audio nodes in the audio engine.
- [`musicSequence`](musicsequence-1z47z.md) *(deprecated)*
