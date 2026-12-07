---
title: "isValid"
path: /documentation/foundation/timer/isvalid
url: https://developer.apple.com/documentation/foundation/timer/isvalid
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isValid

*Instance Property*

A Boolean value that indicates whether the timer is currently valid.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isValid: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the receiver is still capable of firing or [`false`](../../swift/false.md) if the timer has been invalidated and is no longer capable of firing.

## See Also

### Retrieving Timer Information

- [`fireDate`](firedate.md) — The date at which the timer will fire.
- [`timeInterval`](timeinterval.md) — The timer’s time interval, in seconds.
- [`userInfo`](userinfo.md) — The receiver’s `userInfo` object.
