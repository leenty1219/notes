---
title: "NSNotificationPostToAllSessions"
path: /documentation/foundation/nsnotificationposttoallsessions
url: https://developer.apple.com/documentation/foundation/nsnotificationposttoallsessions
kind: var
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSNotificationPostToAllSessions

*Global Variable*

When set, the notification is posted to all sessions. When not set, the notification is sent only to applications within the same login session as the posting task.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var NSNotificationPostToAllSessions: DistributedNotificationCenter.Options { get }
```

## See Also

### Constants

- [`NSNotificationDeliverImmediately`](nsnotificationdeliverimmediately.md) — When set, the notification is delivered immediately to all observers, regardless of their suspension behavior or suspension state. When not set, allows the normal suspension behavior of notification observers to take place.
- [`deliverImmediately`](distributednotificationcenter/options/deliverimmediately.md) — When set, the notification is delivered immediately to all observers, regardless of their suspension behavior or suspension state.
- [`postToAllSessions`](distributednotificationcenter/options/posttoallsessions.md) — When set, the notification is posted to all sessions. When not set, the notification is sent only to applications within the same login session as the posting task.
