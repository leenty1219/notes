---
title: "onSender"
path: /documentation/foundation/notificationqueue/notificationcoalescing/onsender
url: https://developer.apple.com/documentation/foundation/notificationqueue/notificationcoalescing/onsender
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# onSender

*Type Property*

Coalesce notifications with the same object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var onSender: NotificationQueue.NotificationCoalescing { get }
```

## See Also

### Constants

- [`none`](none.md) — Do not coalesce notifications in the queue.
- [`onName`](onname.md) — Coalesce notifications with the same name.
