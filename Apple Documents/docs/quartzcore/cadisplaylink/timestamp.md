---
title: "timestamp"
path: /documentation/quartzcore/cadisplaylink/timestamp
url: https://developer.apple.com/documentation/quartzcore/cadisplaylink/timestamp
kind: property
module: Core Animation
platforms: "iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 14.0+, tvOS 9.0+, visionOS 1.0+"
---

# timestamp

*Instance Property*

The time interval that represents when the last frame displayed.

**Availability:** iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 14.0+, tvOS 9.0+, visionOS 1.0+

```swift
var timestamp: CFTimeInterval { get }
```

## Mentioned in

- [Optimizing iPhone and iPad apps to support ProMotion displays](../optimizing-iphone-and-ipad-apps-to-support-promotion-displays.md)

## Discussion

If you need to calculate what to display next, use [`targetTimestamp`](targettimestamp.md) instead.

## See Also

### Configuring a Display Link

- [`duration`](duration.md) — The time interval between screen refresh updates.
- [`preferredFrameRateRange`](preferredframeraterange.md) — A range of frequencies your app allows for frame updates, affecting how often the system invokes your delegate’s callback.
- [`preferredFramesPerSecond`](preferredframespersecond.md) — A frequency your app prefers for frame updates, affecting how often the system invokes your delegate’s callback. *(deprecated)*
- [`isPaused`](ispaused.md) — A Boolean value that indicates whether the system suspends the display link’s notifications to the target.
- [`targetTimestamp`](targettimestamp.md) — The time interval that represents when the next frame displays.
- [`frameInterval`](frameinterval.md) — The number of frames that must pass before the display link notifies the target again. *(deprecated)*
