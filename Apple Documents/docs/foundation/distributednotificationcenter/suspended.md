---
title: "suspended"
path: /documentation/foundation/distributednotificationcenter/suspended
url: https://developer.apple.com/documentation/foundation/distributednotificationcenter/suspended
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# suspended

*Instance Property*

Suspends or resumes notification delivery.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var suspended: Bool { get set }
```

## Parameters

- `suspended`: [`true`](../../swift/true.md) suspends notification delivery, [`false`](../../swift/false.md) resumes it.

## Discussion

See [`DistributedNotificationCenter.SuspensionBehavior`](suspensionbehavior.md) for details on how the receiver delivers notifications to their observers when normal notification delivery is suspended.

The [`NSApplication`](../../appkit/nsapplication.md) class automatically suspends distributed notification delivery when the application is not active. Applications based on the Application Kit framework should let AppKit manage the suspension of notification delivery. Foundation-only programs may have occasional need to use this method.

## See Also

### Related Documentation

- [`addObserver(_:selector:name:object:suspensionBehavior:)`](addobserver(__selector_name_object_suspensionbehavior_)~51691d.md) — Adds an entry to the receiver’s dispatch table with a specific observer and suspended-notifications behavior, and optional notification name and sender.
- [`postNotificationName(_:object:userInfo:deliverImmediately:)`](postnotificationname(__object_userinfo_deliverimmediately_)~fe3be2.md) — Creates a notification with information and an immediate-delivery specifier, and posts it to the receiver.
