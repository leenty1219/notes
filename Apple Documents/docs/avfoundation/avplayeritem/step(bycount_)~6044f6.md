---
title: "step(byCount:)"
path: /documentation/avfoundation/avplayeritem/step(bycount:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/step(bycount:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# step(byCount:)

*Instance Method*

Moves the player item’s current time forward or backward by a specified number of steps.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated func step(byCount stepCount: Int)
```

## Parameters

- `stepCount`: The number of steps by which to move.

  A positive number steps forward, a negative number steps backward.

## Discussion

The size of each step depends on the receiver’s enabled `AVPlayerItemTrack` objects (see [`tracks`](tracks.md)).

## See Also

### Stepping through media

- [`canStepForward`](canstepforward.md) — A Boolean value that indicates whether the item supports stepping forward.
- [`canStepBackward`](canstepbackward.md) — A Boolean value that indicates whether the item supports stepping backward.
