---
title: "loopRange"
path: /documentation/avfaudio/avmusictrack/looprange
url: https://developer.apple.com/documentation/avfaudio/avmusictrack/looprange
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# loopRange

*Instance Property*

The timestamp range for the loop, in beats.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
var loopRange: AVBeatRange { get set }
```

## Discussion

You set the loop by specifying its beat range.

## See Also

### Configuring the looping state

- [`isLoopingEnabled`](isloopingenabled.md) — A Boolean value that indicates whether the track is in a looping state.
- [`numberOfLoops`](numberofloops.md) — The number of times the track’s loop repeats.
