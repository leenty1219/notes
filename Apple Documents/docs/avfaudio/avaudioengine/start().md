---
title: "start()"
path: /documentation/avfaudio/avaudioengine/start()
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/start()
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# start()

*Instance Method*

Starts the audio engine.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func start() throws
```

## Discussion

This method calls the [`prepare()`](prepare().md) method if you don’t call it after invoking [`stop()`](stop().md). It then starts the audio hardware through the [`AVAudioInputNode`](../avaudioinputnode.md) and [`AVAudioOutputNode`](../avaudiooutputnode.md) instances in the audio engine. This method throws an error when:

- There’s a problem in the structure of the graph, such as the input can’t route to an output or to a recording tap through converter nodes.
- An [`AVAudioSession`](../avaudiosession.md) error occurs.
- The driver fails to start the hardware.

## See Also

### Playing audio

- [`prepare()`](prepare().md) — Prepares the audio engine for starting.
- [`isRunning`](isrunning.md) — A Boolean value that indicates whether the audio engine is running.
- [`pause()`](pause().md) — Pauses the audio engine.
- [`stop()`](stop().md) — Stops the audio engine and releases any previously prepared resources.
- [`reset()`](reset().md) — Resets all audio nodes in the audio engine.
- [`withMusicSequence(_:)`](withmusicsequence(__)~5471f8.md) — Provides scoped access to the AVAudioEngine’s MusicSequence
- [`musicSequence`](musicsequence-1z47z.md) *(deprecated)*
