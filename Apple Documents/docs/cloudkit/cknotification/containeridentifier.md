---
title: "containerIdentifier"
path: /documentation/cloudkit/cknotification/containeridentifier
url: https://developer.apple.com/documentation/cloudkit/cknotification/containeridentifier
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# containerIdentifier

*Instance Property*

The ID of the container with the content that triggers the notification.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
var containerIdentifier: String? { get }
```

## Discussion

Use this property to determine the location of the changed content.

## See Also

### Identifying the Notification

- [`notificationID`](notificationid.md) — The notification’s ID.
- [`CKNotification.ID`](id.md) — An object that uniquely identifies a push notification that a container sends.
- [`notificationType`](notificationtype-swift.property.md) — The type of event that generates the notification.
- [`CKNotification.NotificationType`](notificationtype-swift.enum.md) — Constants that indicate the type of event that generates the push notification.
