---
title: "CKNotification.NotificationType"
path: /documentation/cloudkit/cknotification/notificationtype-swift.enum
url: https://developer.apple.com/documentation/cloudkit/cknotification/notificationtype-swift.enum
kind: enum
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKNotification.NotificationType

*Enumeration*

Constants that indicate the type of event that generates the push notification.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
enum NotificationType
```

## Topics

### Notification Types

- [`CKNotification.NotificationType.query`](notificationtype-swift.enum/query.md) — A notification that CloudKit generates from a query subscription’s predicate.
- [`CKNotification.NotificationType.database`](notificationtype-swift.enum/database.md) — A notification that CloudKit generates when the contents of a database change.
- [`CKNotification.NotificationType.recordZone`](notificationtype-swift.enum/recordzone.md) — A notification that CloudKit generates when the contents of a record zone change.
- [`CKNotification.NotificationType.readNotification`](notificationtype-swift.enum/readnotification.md) — A notification that your app marks as read.

### Initializers

- [`init(rawValue:)`](notificationtype-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Identifying the Notification

- [`notificationID`](notificationid.md) — The notification’s ID.
- [`CKNotification.ID`](id.md) — An object that uniquely identifies a push notification that a container sends.
- [`notificationType`](notificationtype-swift.property.md) — The type of event that generates the notification.
- [`containerIdentifier`](containeridentifier.md) — The ID of the container with the content that triggers the notification.
