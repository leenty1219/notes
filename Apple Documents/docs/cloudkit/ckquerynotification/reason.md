---
title: "CKQueryNotification.Reason"
path: /documentation/cloudkit/ckquerynotification/reason
url: https://developer.apple.com/documentation/cloudkit/ckquerynotification/reason
kind: enum
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKQueryNotification.Reason

*Enumeration*

Constants that indicate the event that triggers the notification.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
enum Reason
```

## Topics

### Constants

- [`CKQueryNotification.Reason.recordCreated`](reason/recordcreated.md) — A notification that indicates the creation of a record matching the subscription’s predicate.
- [`CKQueryNotification.Reason.recordUpdated`](reason/recordupdated.md) — A notification that indicates the update of a record matching the subscription’s predicate.
- [`CKQueryNotification.Reason.recordDeleted`](reason/recorddeleted.md) — A notification that indicates the deletion of a record matching the subscription’s predicate.

### Initializers

- [`init(rawValue:)`](reason/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the Notification Attributes

- [`queryNotificationReason`](querynotificationreason.md) — The event that triggers the push notification.
