---
title: "CKNotification"
path: /documentation/cloudkit/cknotification
url: https://developer.apple.com/documentation/cloudkit/cknotification
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKNotification

*Class*

The abstract base class for CloudKit notifications.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class CKNotification
```

## Overview

Use subclasses of `CKNotification` to extract data from push notifications that the system receives, or to fetch a container’s previous push notifications. In both cases, the object indicates the changed data.

`CKNotification` is an abstract class. When you create a notification from a payload dictionary, the [`init(fromRemoteNotificationDictionary:)`](cknotification/init(fromremotenotificationdictionary_)~6f828a.md) method returns an instance of the appropriate subclass. Similarly, when you fetch notifications from a container, you receive instances of a concrete subclass. `CKNotification` provides information about the push notification and its method of delivery. Subclasses contain specific data that provides the changes.

The system delivers notifications with alerts, badges, or sounds via the `UserNotifications` framework, in the form of a `UNNotification`.

Applications should use the `UserNotifications` framework to interact with the alert, badge, and sound properties of the notification.

Applications may create a [`CKNotification`](cknotification.md) from a `UNNotification` in their `UNUserNotificationCenterDelegate`:

```swift
 func userNotificationCenter(
     _ center: UNUserNotificationCenter, willPresent notification: UNNotification
 ) async -> UNNotificationPresentationOptions {
    let ckNotification = CKNotification(fromRemoteNotificationDictionary: notification.request.content.userInfo)
}
```

Notifications without alerts, badges, or sounds are delivered via an application delegate, in the form of a remote notification.

For example: `UIApplicationDelegate.application(_:didReceiveRemoteNotification:) async`

Applications may create a [`CKNotification`](cknotification.md) from the remote notification in their `UIApplicationDelegate`:

```swift
func application(
    _ application: UIApplication, didReceiveRemoteNotification userInfo: [AnyHashable : Any]
) async -> UIBackgroundFetchResult {
    let ckNotification = CKNotification(fromRemoteNotificationDictionary: userInfo)
}
```

## Topics

### Creating a Notification

- [`init(fromRemoteNotificationDictionary:)`](cknotification/init(fromremotenotificationdictionary_)~6f828a.md) — Creates a new notification using the specified payload data.

### Identifying the Notification

- [`notificationID`](cknotification/notificationid.md) — The notification’s ID.
- [`CKNotification.ID`](cknotification/id.md) — An object that uniquely identifies a push notification that a container sends.
- [`notificationType`](cknotification/notificationtype-swift.property.md) — The type of event that generates the notification.
- [`CKNotification.NotificationType`](cknotification/notificationtype-swift.enum.md) — Constants that indicate the type of event that generates the push notification.
- [`containerIdentifier`](cknotification/containeridentifier.md) — The ID of the container with the content that triggers the notification.

### Getting the Notification’s Status

- [`isPruned`](cknotification/ispruned.md) — A Boolean value that indicates whether the system removes some push notification content before delivery.

### Accessing the Notification Info

- [`alertBody`](cknotification/alertbody.md) — The notification’s alert body. *(deprecated)*
- [`alertLocalizationKey`](cknotification/alertlocalizationkey.md) — The key that identifies the localized text for the alert body. *(deprecated)*
- [`alertLocalizationArgs`](cknotification/alertlocalizationargs.md) — The fields for building a notification’s alert. *(deprecated)*
- [`alertActionLocalizationKey`](cknotification/alertactionlocalizationkey.md) — The key that identifies the localized string for the notification’s action. *(deprecated)*
- [`alertLaunchImage`](cknotification/alertlaunchimage.md) — The filename of an image to use as a launch image. *(deprecated)*
- [`soundName`](cknotification/soundname.md) — The name of the sound file to play when a notification arrives. *(deprecated)*
- [`badge`](cknotification/badge.md) — The value that the app icon’s badge displays. *(deprecated)*
- [`category`](cknotification/category.md) — The name of the action group that corresponds to this notification. *(deprecated)*
- [`subscriptionID`](cknotification/subscriptionid-16ygj.md) — The ID of the subscription that triggers the notification.
- [`subscriptionOwnerUserRecordID`](cknotification/subscriptionowneruserrecordid.md) — The ID of the user record that creates the subscription that generates the push notification.
- [`title`](cknotification/title.md) — The notification’s title. *(deprecated)*
- [`titleLocalizationKey`](cknotification/titlelocalizationkey.md) — The key that identifies the localized string for the notification’s title. *(deprecated)*
- [`titleLocalizationArgs`](cknotification/titlelocalizationargs.md) — The fields for building a notification’s title. *(deprecated)*
- [`subtitle`](cknotification/subtitle.md) — The notification’s subtitle. *(deprecated)*
- [`subtitleLocalizationKey`](cknotification/subtitlelocalizationkey.md) — The key that identifies the localized string for the notification’s subtitle. *(deprecated)*
- [`subtitleLocalizationArgs`](cknotification/subtitlelocalizationargs.md) — The fields for building a notification’s subtitle. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CKDatabaseNotification`](ckdatabasenotification.md) — A notification that triggers when the contents of a database change.
- [`CKQueryNotification`](ckquerynotification.md) — A notification that triggers when a record that matches the subscription’s predicate changes.
- [`CKRecordZoneNotification`](ckrecordzonenotification.md) — A notification that triggers when the contents of a record zone change.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Base Objects

- [`CKSubscription`](cksubscription.md) — An abstract base class for subscriptions.
- [`CKDatabaseOperation`](ckdatabaseoperation.md) — The abstract base class for operations that act upon databases in CloudKit.
