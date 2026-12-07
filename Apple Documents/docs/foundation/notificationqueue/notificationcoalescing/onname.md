---
title: "onName"
path: /documentation/foundation/notificationqueue/notificationcoalescing/onname
url: https://developer.apple.com/documentation/foundation/notificationqueue/notificationcoalescing/onname
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# onName

*Type Property*

Coalesce notifications with the same name.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var onName: NotificationQueue.NotificationCoalescing { get }
```

## See Also

### Constants

- [`none`](none.md) — Do not coalesce notifications in the queue.
- [`onSender`](onsender.md) — Coalesce notifications with the same object.
