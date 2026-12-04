---
title: "CKNotification.ID"
path: /documentation/cloudkit/cknotification/id
url: https://developer.apple.com/documentation/cloudkit/cknotification/id
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKNotification.ID

*Class*

An object that uniquely identifies a push notification that a container sends.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class ID
```

## Overview

You don’t create notification IDs directly. The server creates them when it creates instances of [`CKNotification`](../cknotification.md) that correspond to the push notifications that CloudKit sends to your app. You can compare two IDs using the [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) method to determine whether two notifications are the same. This class defines no methods or properties.

## Topics

### Initializers

- [`init(coder:)`](id/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Identifying the Notification

- [`notificationID`](notificationid.md) — The notification’s ID.
- [`notificationType`](notificationtype-swift.property.md) — The type of event that generates the notification.
- [`CKNotification.NotificationType`](notificationtype-swift.enum.md) — Constants that indicate the type of event that generates the push notification.
- [`containerIdentifier`](containeridentifier.md) — The ID of the container with the content that triggers the notification.
