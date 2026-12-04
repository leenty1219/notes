---
title: "userNotificationCenter(_:shouldPresent:)"
path: /documentation/foundation/nsusernotificationcenterdelegate/usernotificationcenter(_:shouldpresent:)
url: https://developer.apple.com/documentation/foundation/nsusernotificationcenterdelegate/usernotificationcenter(_:shouldpresent:)
kind: method
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# userNotificationCenter(_:shouldPresent:)

*Instance Method*

Sent to the delegate when the user notification center has decided not to present your notification.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
optional func userNotificationCenter(_ center: NSUserNotificationCenter, shouldPresent notification: NSUserNotification) -> Bool
```

## Parameters

- `center`: The user notification center.
- `notification`: The user notification object.

## Return Value

[`true`](../../swift/true.md) if the user notification should be displayed regardless; [`false`](../../swift/false.md) otherwise.
