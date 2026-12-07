---
title: "NotificationQueue"
path: /documentation/foundation/notificationqueue
url: https://developer.apple.com/documentation/foundation/notificationqueue
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NotificationQueue

*Class*

A notification center buffer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NotificationQueue
```

## Overview

Whereas a notification center distributes notifications when posted, notifications placed into the queue can be delayed until the end of the current pass through the run loop or until the run loop is idle. Duplicate notifications can be coalesced so that only one notification is sent although multiple notifications are posted.

A notification queue maintains notifications in first in, first out (FIFO) order. When a notification moves to the front of the queue, the queue posts it to the notification center, which in turn dispatches the notification to all objects registered as observers.

Every thread has a default notification queue, which is associated with the default notification center for the process. You can create your own notification queues and have multiple queues per center and thread.

## Topics

### Creating Notification Queues

- [`init(notificationCenter:)`](notificationqueue/init(notificationcenter_)~21a3fa.md) — Initializes and returns a notification queue for the specified notification center.

### Getting the Default Queue

- [`default`](notificationqueue/default.md) — Returns the default notification queue for the current thread.

### Managing Notifications

- [`enqueue(_:postingStyle:coalesceMask:forModes:)`](notificationqueue/enqueue(__postingstyle_coalescemask_formodes_)~88b4c6.md) — Adds a notification to the notification queue with a specified posting style, criteria for coalescing, and run loop mode.
- [`enqueue(_:postingStyle:)`](notificationqueue/enqueue(__postingstyle_)~c9a6a7.md) — Adds a notification to the notification queue with a specified posting style.
- [`dequeueNotifications(matching:coalesceMask:)`](notificationqueue/dequeuenotifications(matching_coalescemask_)~ce1456.md) — Removes all notifications from the queue that match a provided notification using provided matching criteria.

### Constants

- [`NotificationQueue.NotificationCoalescing`](notificationqueue/notificationcoalescing.md) — The constants that specify how notifications are coalesced.
- [`NotificationQueue.PostingStyle`](notificationqueue/postingstyle.md) — The constants that specify when notifications are posted.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Notifications

- [`Notification`](notification.md) — A container for information broadcast through a notification center to all registered observers.
- [`NotificationCenter`](notificationcenter.md) — A notification dispatch mechanism that enables the broadcast of information to registered observers.
