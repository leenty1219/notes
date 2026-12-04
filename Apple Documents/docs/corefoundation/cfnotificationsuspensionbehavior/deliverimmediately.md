---
title: "CFNotificationSuspensionBehavior.deliverImmediately"
path: /documentation/corefoundation/cfnotificationsuspensionbehavior/deliverimmediately
url: https://developer.apple.com/documentation/corefoundation/cfnotificationsuspensionbehavior/deliverimmediately
kind: case
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNotificationSuspensionBehavior.deliverImmediately

*Case*

The server will deliver notifications of the specified name and object whether or not the application is in the background. When a notification with this suspension behavior is matched, it has the effect of first flushing any queued notifications.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case deliverImmediately
```

## See Also

### Constants

- [`CFNotificationSuspensionBehavior.drop`](drop.md) — The server will not queue any notifications of the specified name and object while the receiving application is in the background.
- [`CFNotificationSuspensionBehavior.coalesce`](coalesce.md) — The server will only queue the last notification of the specified name and object; earlier notifications are dropped.
- [`CFNotificationSuspensionBehavior.hold`](hold.md) — The server will hold all matching notifications until the queue has been filled (queue size determined by the server) at which point the server may flush queued notifications.
