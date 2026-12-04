---
title: "Notification"
path: /documentation/foundation/notification
url: https://developer.apple.com/documentation/foundation/notification
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Notification

*Structure*

A container for information broadcast through a notification center to all registered observers.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Notification
```

## Topics

### Creating a Notification

- [`init(name:object:userInfo:)`](notification/init(name_object_userinfo_)~961444.md) — Initializes a new notification.
- [`Notification.Name`](notification/name-swift.typealias.md) — An alias for a type used to represent the name of a notification.
- [`NSNotification.Name`](nsnotification/name-swift.struct.md) — A structure that defines the name of a notification.

### Getting Notification Information

- [`name`](notification/name-swift.property.md) — A tag identifying the notification.
- [`object`](notification/object.md) — An object that the poster wishes to send to observers.
- [`userInfo`](notification/userinfo.md) — Storage for values or objects related to this notification.

### Using Reference Types

- [`NSNotification`](nsnotification.md) — A container for information broadcast through a notification center to all registered observers.

### Operators

- [`==(_:_:)`](notification/==(____)~01cdb1.md) — Compare two notifications for equality.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`ReferenceConvertible`](referenceconvertible.md) — A decoration applied to types that are backed by a Foundation reference type.

## See Also

### Notifications

- [`NotificationCenter`](notificationcenter.md) — A notification dispatch mechanism that enables the broadcast of information to registered observers.
- [`NotificationQueue`](notificationqueue.md) — A notification center buffer.
