---
title: "timeInterval"
path: /documentation/foundation/timer/timeinterval
url: https://developer.apple.com/documentation/foundation/timer/timeinterval
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# timeInterval

*Instance Property*

The timer’s time interval, in seconds.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var timeInterval: TimeInterval { get }
```

## Discussion

If the timer is non-repeating, returns `0` even if a time interval was set.

## See Also

### Retrieving Timer Information

- [`isValid`](isvalid.md) — A Boolean value that indicates whether the timer is currently valid.
- [`fireDate`](firedate.md) — The date at which the timer will fire.
- [`userInfo`](userinfo.md) — The receiver’s `userInfo` object.
