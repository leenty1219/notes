---
title: "deliverImmediately"
path: /documentation/foundation/distributednotificationcenter/options/deliverimmediately
url: https://developer.apple.com/documentation/foundation/distributednotificationcenter/options/deliverimmediately
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# deliverImmediately

*Type Property*

When set, the notification is delivered immediately to all observers, regardless of their suspension behavior or suspension state.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
static var deliverImmediately: DistributedNotificationCenter.Options { get }
```

## See Also

### Constants

- [`NSNotificationDeliverImmediately`](../../nsnotificationdeliverimmediately.md) — When set, the notification is delivered immediately to all observers, regardless of their suspension behavior or suspension state. When not set, allows the normal suspension behavior of notification observers to take place.
- [`NSNotificationPostToAllSessions`](../../nsnotificationposttoallsessions.md) — When set, the notification is posted to all sessions. When not set, the notification is sent only to applications within the same login session as the posting task.
- [`postToAllSessions`](posttoallsessions.md) — When set, the notification is posted to all sessions. When not set, the notification is sent only to applications within the same login session as the posting task.
