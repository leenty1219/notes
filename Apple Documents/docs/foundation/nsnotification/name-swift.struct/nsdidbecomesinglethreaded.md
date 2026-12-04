---
title: "NSDidBecomeSingleThreaded"
path: /documentation/foundation/nsnotification/name-swift.struct/nsdidbecomesinglethreaded
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/nsdidbecomesinglethreaded
kind: property
module: Foundation
platforms: "iOS 2.0+ (deprecated 26.0), iPadOS 2.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.0+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 2.0+ (deprecated 26.0)"
---

# NSDidBecomeSingleThreaded

*Type Property*

Not implemented.

**Availability:** iOS 2.0+ (deprecated 26.0), iPadOS 2.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.0+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 2.0+ (deprecated 26.0)

```swift
static let NSDidBecomeSingleThreaded: NSNotification.Name
```

## See Also

### Notifications

- [`NSThreadWillExit`](nsthreadwillexit.md) — An `NSThread` object posts this notification when it receives the [`exit()`](../../thread/exit().md) message, before the thread exits. Observer methods invoked to receive this notification execute in the exiting thread, before it exits. *(deprecated)*
- [`NSWillBecomeMultiThreaded`](nswillbecomemultithreaded.md) — Posted when the first thread is detached from the current thread. The `NSThread` class posts this notification at most once—the first time a thread is detached using [`detachNewThreadSelector(_:toTarget:with:)`](../../thread/detachnewthr... *(deprecated)*
