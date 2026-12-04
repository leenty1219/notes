---
title: "canStepForward"
path: /documentation/avfoundation/avplayeritem/canstepforward
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/canstepforward
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# canStepForward

*Instance Property*

A Boolean value that indicates whether the item supports stepping forward.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated var canStepForward: Bool { get }
```

## Discussion

Once the item becomes ready to play, the value of this property does not change. This behavior applies even when boundary conditions, such as when the item’s current time is equal to its end time, have been reached.

## See Also

### Stepping through media

- [`canStepBackward`](canstepbackward.md) — A Boolean value that indicates whether the item supports stepping backward.
- [`step(byCount:)`](step(bycount_)~6044f6.md) — Moves the player item’s current time forward or backward by a specified number of steps.
