---
title: "none"
path: /documentation/foundation/notificationqueue/notificationcoalescing/none
url: https://developer.apple.com/documentation/foundation/notificationqueue/notificationcoalescing/none
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# none

*Type Property*

Do not coalesce notifications in the queue.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var none: NotificationQueue.NotificationCoalescing { get }
```

## See Also

### Constants

- [`onName`](onname.md) — Coalesce notifications with the same name.
- [`onSender`](onsender.md) — Coalesce notifications with the same object.
