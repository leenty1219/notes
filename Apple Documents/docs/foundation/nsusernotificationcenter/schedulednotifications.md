---
title: "scheduledNotifications"
path: /documentation/foundation/nsusernotificationcenter/schedulednotifications
url: https://developer.apple.com/documentation/foundation/nsusernotificationcenter/schedulednotifications
kind: property
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# scheduledNotifications

*Instance Property*

Specifies an array of scheduled user notifications that have not yet been delivered.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
var scheduledNotifications: [NSUserNotification] { get set }
```

## Discussion

Newly scheduled notifications are added to the end of the array. You may also bulk-schedule notifications by setting this array. Bulk setting new scheduled notifications unschedules existing notifications.

> **Note**
>
>  The scheduled user notification could be changing to a delivered notification at the time you are calling this method. and if that case the user notification will still be delivered.

## See Also

### Managing the Scheduled Notification Queue

- [`scheduleNotification(_:)`](schedulenotification(__)~48e942.md) — Schedules the specified user notification. *(deprecated)*
- [`removeScheduledNotification(_:)`](removeschedulednotification(__)~e0c8ad.md) — Removes the specified user notification for the scheduled notifications. *(deprecated)*
