---
title: "category"
path: /documentation/cloudkit/cksubscription/notificationinfo-swift.class/category
url: https://developer.apple.com/documentation/cloudkit/cksubscription/notificationinfo-swift.class/category
kind: property
module: CloudKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# category

*Instance Property*

The name of the action group that corresponds to this notification.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var category: String? { get set }
```

## Discussion

Categories allow you to present custom actions to the user on your push notifications. For more information, see [`UIMutableUserNotificationCategory`](../../../uikit/uimutableusernotificationcategory.md).

## See Also

### Grouping Notifications

- [`collapseIDKey`](collapseidkey.md) — A value that the system uses to coalesce unseen push notifications.
