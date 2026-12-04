---
title: "isLoopingEnabled"
path: /documentation/avfaudio/avmusictrack/isloopingenabled
url: https://developer.apple.com/documentation/avfaudio/avmusictrack/isloopingenabled
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# isLoopingEnabled

*Instance Property*

A Boolean value that indicates whether the track is in a looping state.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
var isLoopingEnabled: Bool { get set }
```

## Discussion

If you don’t set [`loopRange`](looprange.md), the framework loops the full track.

## See Also

### Configuring the looping state

- [`loopRange`](looprange.md) — The timestamp range for the loop, in beats.
- [`numberOfLoops`](numberofloops.md) — The number of times the track’s loop repeats.
