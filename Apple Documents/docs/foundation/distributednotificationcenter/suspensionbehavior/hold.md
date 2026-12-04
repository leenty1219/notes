---
title: "DistributedNotificationCenter.SuspensionBehavior.hold"
path: /documentation/foundation/distributednotificationcenter/suspensionbehavior/hold
url: https://developer.apple.com/documentation/foundation/distributednotificationcenter/suspensionbehavior/hold
kind: case
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# DistributedNotificationCenter.SuspensionBehavior.hold

*Case*

The server holds all matching notifications until the queue has been filled (queue size determined by the server), at which point the server may flush queued notifications.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
case hold
```

## See Also

### Constants

- [`DistributedNotificationCenter.SuspensionBehavior.drop`](drop.md) — The server doesn’t queue any notifications with this name and object until the notification center resumes notification delivery.
- [`DistributedNotificationCenter.SuspensionBehavior.coalesce`](coalesce.md) — The server only queues the last notification of the specified name and object; earlier notifications are dropped. In cover methods for which suspension behavior is not an explicit argument, `NSNotificationSuspensionBehaviorCoalesce` is t...
- [`DistributedNotificationCenter.SuspensionBehavior.deliverImmediately`](deliverimmediately.md)
