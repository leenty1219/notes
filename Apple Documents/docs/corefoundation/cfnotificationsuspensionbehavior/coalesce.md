---
title: "CFNotificationSuspensionBehavior.coalesce"
path: /documentation/corefoundation/cfnotificationsuspensionbehavior/coalesce
url: https://developer.apple.com/documentation/corefoundation/cfnotificationsuspensionbehavior/coalesce
kind: case
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNotificationSuspensionBehavior.coalesce

*Case*

The server will only queue the last notification of the specified name and object; earlier notifications are dropped.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case coalesce
```

## See Also

### Constants

- [`CFNotificationSuspensionBehavior.drop`](drop.md) — The server will not queue any notifications of the specified name and object while the receiving application is in the background.
- [`CFNotificationSuspensionBehavior.hold`](hold.md) — The server will hold all matching notifications until the queue has been filled (queue size determined by the server) at which point the server may flush queued notifications.
- [`CFNotificationSuspensionBehavior.deliverImmediately`](deliverimmediately.md) — The server will deliver notifications of the specified name and object whether or not the application is in the background. When a notification with this suspension behavior is matched, it has the effect of first flushing any queued noti...
