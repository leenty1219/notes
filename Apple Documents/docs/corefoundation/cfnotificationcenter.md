---
title: "CFNotificationCenter"
path: /documentation/corefoundation/cfnotificationcenter
url: https://developer.apple.com/documentation/corefoundation/cfnotificationcenter
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNotificationCenter

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFNotificationCenter
```

## Overview

A CFNotificationCenter object provides the means by which you can send a message, or notification, to any number of recipients, or observers, without having to know anything about the recipients. A notification message consists of a notification name (a CFString), a pointer value that identifies the object posting the notification, and an optional dictionary that contains additional information about the particular notification.

To register as an observer of a notification, you call [`CFNotificationCenterAddObserver(_:_:_:_:_:_:)`](cfnotificationcenteraddobserver(____________)~254c57.md), providing an identifier for your observer, the callback function that should be called when the notification is posted, and the name of the notification and the object in which you are interested. The observer identifier is passed back to the callback function, along with the notification information. You can use the identifier to distinguish multiple observers using the same callback function. The identifier is also used to unregister the observer with [`CFNotificationCenterRemoveObserver(_:_:_:_:)`](cfnotificationcenterremoveobserver(________)~44a7c3.md) and [`CFNotificationCenterRemoveEveryObserver(_:_:)`](cfnotificationcenterremoveeveryobserver(____)~78997c.md).

To send a notification, you call [`CFNotificationCenterPostNotification(_:_:_:_:_:)`](cfnotificationcenterpostnotification(__________)~e53a84.md), passing in the notification information. The notification center then looks up all the observers that registered for this notification and sends the notification information to their callback functions.

There are three types of CFNotificationCenter—a distributed notification center, a local notification center, and a Darwin notification center—an application may have at most one of each type. The distributed notification is obtained with [`CFNotificationCenterGetDistributedCenter()`](cfnotificationcentergetdistributedcenter().md). A distributed notification center delivers notifications between applications. In this case, the notification object must always be a CFString object and the notification dictionary must contain only property list values. The local and Darwin notification centers are available in macOS 10.4 and later, and obtained using [`CFNotificationCenterGetLocalCenter()`](cfnotificationcentergetlocalcenter().md) and [`CFNotificationCenterGetDarwinNotifyCenter()`](cfnotificationcentergetdarwinnotifycenter().md) respectively.

Unlike some other Core Foundation opaque types with names similar to a Cocoa Foundation class (such as CFString and `NSString`), CFNotificationCenter objects cannot be cast (“toll-free bridged”) to [`NotificationCenter`](../foundation/notificationcenter.md) objects or vice-versa.

## Topics

### Accessing a Notification Center

- [`CFNotificationCenterGetDarwinNotifyCenter()`](cfnotificationcentergetdarwinnotifycenter().md) — Returns the application’s Darwin notification center.
- [`CFNotificationCenterGetDistributedCenter()`](cfnotificationcentergetdistributedcenter().md) — Returns the application’s distributed notification center.
- [`CFNotificationCenterGetLocalCenter()`](cfnotificationcentergetlocalcenter().md) — Returns the application’s local notification center.

### Posting a Notification

- [`CFNotificationCenterPostNotification(_:_:_:_:_:)`](cfnotificationcenterpostnotification(__________)~e53a84.md) — Posts a notification for an object.
- [`CFNotificationCenterPostNotificationWithOptions(_:_:_:_:_:)`](cfnotificationcenterpostnotificationwithoptions(__________)~c7637c.md) — Posts a notification for an object using specified options.

### Adding and Removing Observers

- [`CFNotificationCenterAddObserver(_:_:_:_:_:_:)`](cfnotificationcenteraddobserver(____________)~254c57.md) — Registers an observer to receive notifications.
- [`CFNotificationCenterRemoveEveryObserver(_:_:)`](cfnotificationcenterremoveeveryobserver(____)~78997c.md) — Stops an observer from receiving any notifications from any object.
- [`CFNotificationCenterRemoveObserver(_:_:_:_:)`](cfnotificationcenterremoveobserver(________)~44a7c3.md) — Stops an observer from receiving certain notifications.

### Getting the CFNotificationCenter Type ID

- [`CFNotificationCenterGetTypeID()`](cfnotificationcentergettypeid().md) — Returns the type identifier for the CFNotificationCenter opaque type.

### Callbacks

- [`CFNotificationCallback`](cfnotificationcallback.md) — Callback function invoked for each observer of a notification when the notification is posted.

### Constants

- [`CFNotificationSuspensionBehavior`](cfnotificationsuspensionbehavior.md) — Suspension flags that indicate how distributed notifications should be handled when the receiving application is in the background.
- [Notification Posting Options](1569610-notification-posting-options.md) — Possible options when posting notifications.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Notification Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Notifications/Introduction/introNotifications.html#//apple_ref/doc/uid/10000043i)

### Opaque Types

- [`CFAllocator`](cfallocator.md)
- [`CFArray`](cfarray.md)
- [`CFAttributedString`](cfattributedstring.md)
- [`CFBag`](cfbag.md)
- [`CFBinaryHeap`](cfbinaryheap.md)
- [`CFBitVector`](cfbitvector.md)
- [`CFBoolean`](cfboolean.md)
- [`CFBundle`](cfbundle.md)
- [`CFCalendar`](cfcalendar.md)
- [`CFCharacterSet`](cfcharacterset.md)
- [`CFData`](cfdata.md)
- [`CFDate`](cfdate.md)
- [`CFDateFormatter`](cfdateformatter.md)
- [`CFDictionary`](cfdictionary.md)
- [`CFError`](cferror.md)
