---
title: "musicSequence"
path: /documentation/avfaudio/avaudioengine/musicsequence-3u74x
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/musicsequence-3u74x
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# musicSequence

*Instance Property*

The music sequence instance that you attach to the audio engine, if any.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```occ
@property (nonatomic, nullable) MusicSequence musicSequence;
```

## See Also

### Playing audio

- [`prepare()`](prepare().md) — Prepares the audio engine for starting.
- [`start()`](start().md) — Starts the audio engine.
- [`isRunning`](isrunning.md) — A Boolean value that indicates whether the audio engine is running.
- [`pause()`](pause().md) — Pauses the audio engine.
- [`stop()`](stop().md) — Stops the audio engine and releases any previously prepared resources.
- [`reset()`](reset().md) — Resets all audio nodes in the audio engine.
