---
title: "NSNotification"
path: /documentation/foundation/nsnotification
url: https://developer.apple.com/documentation/foundation/nsnotification
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSNotification

*Class*

A container for information broadcast through a notification center to all registered observers.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSNotification
```

## Overview

In Swift, this object bridges to [`Notification`](notification.md); use [`NSNotification`](nsnotification.md) when you need reference semantics or other Foundation-specific behavior.

A notification contains a name, an object, and an optional dictionary, and is broadcast to by instances of  [`NotificationCenter`](notificationcenter.md) or [`DistributedNotificationCenter`](distributednotificationcenter.md). The name is a tag identifying the notification. The object is any object that the poster of the notification wants to send to observers of that notification (typically, the object posting the notification). The dictionary stores other related objects, if any. [`NSNotification`](nsnotification.md) objects are immutable.

You don’t usually create your own notifications directly, but instead call the [`NotificationCenter`](notificationcenter.md) methods [`post(name:object:)`](notificationcenter/post(name_object_)~cae4a8.md) and [`post(name:object:userInfo:)`](notificationcenter/post(name_object_userinfo_)~970875.md).

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`Notification`](notification.md) structure, which bridges to the [`NSNotification`](nsnotification.md) class. For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

### Object Comparison

The objects of a notification are compared using pointer equality for local notifications. Distributed notifications use strings as their objects, and those strings are compared using [`isEqual(_:)`](../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md), because pointer equality doesn’t make sense across process boundaries.

### Creating Subclasses

You can subclass [`NSNotification`](nsnotification.md) to contain information in addition to the notification name, object, and dictionary. This extra data must be agreed upon between notifiers and observers.

[`NotificationCenter`](notificationcenter.md) is a class cluster with no instance variables. As such, you must subclass [`NSNotification`](nsnotification.md) and override the primitive methods [`name`](nsnotification/name-swift.property.md), [`object`](nsnotification/object.md), and [`userInfo`](nsnotification/userinfo.md). You can choose any designated initializer you like, but be sure that your initializer does not call [`init`](nsnotification/init.md) on `super` ([`NSNotification`](nsnotification.md) is not meant to be instantiated directly, and its `init` method raises an exception).

## Topics

### Creating Notifications

- [`init(coder:)`](nsnotification/init(coder_)~4dd5ba.md) — Initializes a notification with the data from an unarchiver.
- [`init(name:object:)`](nsnotification/init(name_object_)~a7d30c.md) — Returns a new notification object with a specified name and object.
- [`init(name:object:userInfo:)`](nsnotification/init(name_object_userinfo_)~961444.md) — Initializes a notification with a specified name, object, and user information.
- [`NSNotification.Name`](nsnotification/name-swift.struct.md) — A structure that defines the name of a notification.

### Getting Notification Information

- [`name`](nsnotification/name-swift.property.md) — The name of the notification.
- [`object`](nsnotification/object.md) — The object associated with the notification.
- [`userInfo`](nsnotification/userinfo.md) — The user information dictionary associated with the notification.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Related Documentation

- [Notification Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Notifications/Introduction/introNotifications.html#//apple_ref/doc/uid/10000043i)
