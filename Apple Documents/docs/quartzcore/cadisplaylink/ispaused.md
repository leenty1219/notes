---
title: "isPaused"
path: /documentation/quartzcore/cadisplaylink/ispaused
url: https://developer.apple.com/documentation/quartzcore/cadisplaylink/ispaused
kind: property
module: Core Animation
platforms: "iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 14.0+, tvOS 9.0+, visionOS 1.0+"
---

# isPaused

*Instance Property*

A Boolean value that indicates whether the system suspends the display link’s notifications to the target.

**Availability:** iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 14.0+, tvOS 9.0+, visionOS 1.0+

```swift
var isPaused: Bool { get set }
```

## Discussion

The default value is [`false`](../../swift/false.md). If [`true`](../../swift/true.md), the display link doesn’t send notifications to the target.

This property is thread safe, so you can set it from a thread separate to the one in which the display link runs.

## See Also

### Configuring a Display Link

- [`duration`](duration.md) — The time interval between screen refresh updates.
- [`preferredFrameRateRange`](preferredframeraterange.md) — A range of frequencies your app allows for frame updates, affecting how often the system invokes your delegate’s callback.
- [`preferredFramesPerSecond`](preferredframespersecond.md) — A frequency your app prefers for frame updates, affecting how often the system invokes your delegate’s callback. *(deprecated)*
- [`timestamp`](timestamp.md) — The time interval that represents when the last frame displayed.
- [`targetTimestamp`](targettimestamp.md) — The time interval that represents when the next frame displays.
- [`frameInterval`](frameinterval.md) — The number of frames that must pass before the display link notifies the target again. *(deprecated)*
