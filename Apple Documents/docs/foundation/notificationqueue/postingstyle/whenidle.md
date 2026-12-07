---
title: "NotificationQueue.PostingStyle.whenIdle"
path: /documentation/foundation/notificationqueue/postingstyle/whenidle
url: https://developer.apple.com/documentation/foundation/notificationqueue/postingstyle/whenidle
kind: case
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NotificationQueue.PostingStyle.whenIdle

*Case*

The notification is posted when the run loop is idle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case whenIdle
```

## See Also

### Constants

- [`NotificationQueue.PostingStyle.asap`](asap.md) — The notification is posted at the end of the current notification callout or timer.
- [`NotificationQueue.PostingStyle.now`](now.md) — The notification is posted immediately after coalescing.
