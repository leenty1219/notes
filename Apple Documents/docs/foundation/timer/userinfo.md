---
title: "userInfo"
path: /documentation/foundation/timer/userinfo
url: https://developer.apple.com/documentation/foundation/timer/userinfo
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# userInfo

*Instance Property*

The receiver’s `userInfo` object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var userInfo: Any? { get }
```

## Discussion

Do not access this property after the timer is invalidated. Use [`isValid`](isvalid.md) to test whether the timer is valid.

## See Also

### Related Documentation

- [`init(timeInterval:target:selector:userInfo:repeats:)`](init(timeinterval_target_selector_userinfo_repeats_)~da74ed.md) — Initializes a timer object with the specified object and selector.
- [`scheduledTimer(timeInterval:target:selector:userInfo:repeats:)`](scheduledtimer(timeinterval_target_selector_userinfo_repeats_)~3a7224.md) — Creates a timer and schedules it on the current run loop in the default mode.
- [`invalidate()`](invalidate().md) — Stops the timer from ever firing again and requests its removal from its run loop.

### Retrieving Timer Information

- [`isValid`](isvalid.md) — A Boolean value that indicates whether the timer is currently valid.
- [`fireDate`](firedate.md) — The date at which the timer will fire.
- [`timeInterval`](timeinterval.md) — The timer’s time interval, in seconds.
