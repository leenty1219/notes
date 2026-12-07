---
title: "NSUserNotificationCenter"
path: /documentation/foundation/nsusernotificationcenter
url: https://developer.apple.com/documentation/foundation/nsusernotificationcenter
kind: class
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# NSUserNotificationCenter

*Class*

An object that delivers notifications from apps to the user.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
class NSUserNotificationCenter
```

## Overview

When a user notification’s delivery date has been reached, or it’s manually delivered, the notification center may display the notification to the user. The user notification center reserves the right to decide if a delivered user notification is presented to the user. For example, it may suppress the notification if the application is already frontmost (the delegate can override this action). The application can check the result of this decision by examining the [`isPresented`](nsusernotification/ispresented.md) property of a delivered user notification.

[`NSUserNotification`](nsusernotification.md) instances the `NSUserNotificationCenter` are tracking will be in one of two states: scheduled or delivered. A scheduled user notification has a [`deliveryDate`](nsusernotification/deliverydate.md). On that delivery date, the notification will move from being scheduled to being delivered. Note that the user notification may be displayed later than the delivery date depending on many factors.

A delivered user notification has an [`actualDeliveryDate`](nsusernotification/actualdeliverydate.md). That’s the date when it moved from being scheduled to delivered, or when it was manually delivered using the [`deliver(_:)`](nsusernotificationcenter/deliver(__)~2f358f.md) method.

The application and the user notification center are both ultimately subject to the user’s preferences. If the user decides to hide all alerts from your application, the `presented` property will still behave as above, but the user won’t see any animation or hear any sound.

The [`NSUserNotificationCenterDelegate`](nsusernotificationcenterdelegate.md) provides more information about the delivered user notification and allows forcing the display of a user notification even if the application is frontmost.

> **Note**
>
>  It the user wakes more than 15 minutes after a scheduled notification is scheduled to fire, it’s discarded. If the notification repeats with an interval less than 15 minutes, then it expires in 1 minute. Expired notifications are just discarded, unless they repeat, in which case, they stay in the scheduled list and just fire again later.

> **Important**
>
>  Many of the NSUserNotificationCenter class’s methods involve talking to a server process, so calling them repeatedly can have a negative effect on performance.

### Threading Information

The `NSUserNotificationCenter` class and the [`NSUserNotification`](nsusernotification.md) class are both thread safe.

## Topics

### Creating the Default User Notification Center

- [`default`](nsusernotificationcenter/default.md) — Returns the default user notification center. *(deprecated)*

### Managing the Scheduled Notification Queue

- [`scheduleNotification(_:)`](nsusernotificationcenter/schedulenotification(__)~48e942.md) — Schedules the specified user notification. *(deprecated)*
- [`scheduledNotifications`](nsusernotificationcenter/schedulednotifications.md) — Specifies an array of scheduled user notifications that have not yet been delivered. *(deprecated)*
- [`removeScheduledNotification(_:)`](nsusernotificationcenter/removeschedulednotification(__)~e0c8ad.md) — Removes the specified user notification for the scheduled notifications. *(deprecated)*

### Managing the Delivered Notifications

- [`deliver(_:)`](nsusernotificationcenter/deliver(__)~2f358f.md) — Deliver the specified user notification. *(deprecated)*
- [`deliveredNotifications`](nsusernotificationcenter/deliverednotifications.md) — An array of all user notifications delivered to the notification center. *(deprecated)*
- [`removeDeliveredNotification(_:)`](nsusernotificationcenter/removedeliverednotification(__)~87825a.md) — Remove a delivered user notification from the user notification center. *(deprecated)*
- [`removeAllDeliveredNotifications()`](nsusernotificationcenter/removealldeliverednotifications().md) — Remove all delivered user notifications from the user notification center. *(deprecated)*

### Getting and Setting the Delegate

- [`delegate`](nsusernotificationcenter/delegate.md) — Specifies the notification center delegate. *(deprecated)*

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

### User Notifications

- [`NSUserNotification`](nsusernotification.md) — A notification that can be scheduled for display in the notification center. *(deprecated)*
- [`NSUserNotificationAction`](nsusernotificationaction.md) — An action that the user can take in response to receiving a notification. *(deprecated)*
- [`NSUserNotificationCenterDelegate`](nsusernotificationcenterdelegate.md) — An interface that enables customizing the behavior of the default notification center.
