---
title: "numberOfLoops"
path: /documentation/avfaudio/avmusictrack/numberofloops
url: https://developer.apple.com/documentation/avfaudio/avmusictrack/numberofloops
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# numberOfLoops

*Instance Property*

The number of times the track’s loop repeats.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
var numberOfLoops: Int { get set }
```

## Discussion

Use the value [`AVMusicTrackLoopCount.forever`](../avmusictrackloopcount/forever.md) to loop the track forever. Otherwise, valid values start at `1`.

## See Also

### Configuring the looping state

- [`isLoopingEnabled`](isloopingenabled.md) — A Boolean value that indicates whether the track is in a looping state.
- [`loopRange`](looprange.md) — The timestamp range for the loop, in beats.
