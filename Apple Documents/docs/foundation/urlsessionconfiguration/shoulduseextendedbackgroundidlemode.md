---
title: "shouldUseExtendedBackgroundIdleMode"
path: /documentation/foundation/urlsessionconfiguration/shoulduseextendedbackgroundidlemode
url: https://developer.apple.com/documentation/foundation/urlsessionconfiguration/shoulduseextendedbackgroundidlemode
kind: property
module: Foundation
platforms: "iOS 9.0+ (deprecated 18.4), iPadOS 9.0+ (deprecated 18.4), Mac Catalyst 13.1+ (deprecated 18.4), macOS 10.11+ (deprecated 15.4), tvOS 9.0+ (deprecated 18.4), visionOS 1.0+ (deprecated 2.4), watchOS 2.0+ (deprecated 11.4)"
---

# shouldUseExtendedBackgroundIdleMode

*Instance Property*

A Boolean value that indicates whether TCP connections should be kept open when the app moves to the background.

**Availability:** iOS 9.0+ (deprecated 18.4), iPadOS 9.0+ (deprecated 18.4), Mac Catalyst 13.1+ (deprecated 18.4), macOS 10.11+ (deprecated 15.4), tvOS 9.0+ (deprecated 18.4), visionOS 1.0+ (deprecated 2.4), watchOS 2.0+ (deprecated 11.4)

```swift
var shouldUseExtendedBackgroundIdleMode: Bool { get set }
```

## Discussion

In addition to requesting that the connection be kept open, setting this value to [`true`](../../swift/true.md) asks the system to delay reclaiming the connection when the app moves to the background.

## See Also

### Related Documentation

- [Networking and Multitasking](https://developer.apple.com/library/archive/technotes/tn2277/_index.html#//apple_ref/doc/uid/DTS40010841)

### Supporting background transfers

- [`sessionSendsLaunchEvents`](sessionsendslaunchevents.md) — A Boolean value that indicates whether the app should be resumed or launched in the background when transfers finish.
- [`isDiscretionary`](isdiscretionary.md) — A Boolean value that determines whether background tasks can be scheduled at the discretion of the system for optimal performance.
