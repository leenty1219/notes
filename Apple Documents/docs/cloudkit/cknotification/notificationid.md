---
title: "notificationID"
path: /documentation/cloudkit/cknotification/notificationid
url: https://developer.apple.com/documentation/cloudkit/cknotification/notificationid
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# notificationID

*Instance Property*

The notification’s ID.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
@NSCopying var notificationID: CKNotification.ID? { get }
```

## Discussion

Use this property to differentiate notifications.

## See Also

### Identifying the Notification

- [`CKNotification.ID`](id.md) — An object that uniquely identifies a push notification that a container sends.
- [`notificationType`](notificationtype-swift.property.md) — The type of event that generates the notification.
- [`CKNotification.NotificationType`](notificationtype-swift.enum.md) — Constants that indicate the type of event that generates the push notification.
- [`containerIdentifier`](containeridentifier.md) — The ID of the container with the content that triggers the notification.
