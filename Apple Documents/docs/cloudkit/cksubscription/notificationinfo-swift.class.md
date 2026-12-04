---
title: "CKSubscription.NotificationInfo"
path: /documentation/cloudkit/cksubscription/notificationinfo-swift.class
url: https://developer.apple.com/documentation/cloudkit/cksubscription/notificationinfo-swift.class
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 6.0+"
---

# CKSubscription.NotificationInfo

*Class*

An object that describes the configuration of a subscription’s push notifications.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 6.0+

```swift
class NotificationInfo
```

## Overview

When configuring a subscription, use this class to specify the type of push notifications you want to generate when conditions meet the subscription’s trigger. You can provide content that the system displays to the user, describe the sounds to play, and indicate whether the app’s icon has a badge. You can request that the notification include information about the record that triggers it.

When your app receives a push notification that a subscription generates, instantiate an instance of [`CKNotification`](../cknotification.md) using the [`init(fromRemoteNotificationDictionary:)`](../cknotification/init(fromremotenotificationdictionary_)~6f828a.md) method and pass the notification’s payload. The object that the method returns contains the data you specify when configuring the subscription.

For more information about push notification alerts and how they display to the user, see [Apple Push Notification Service](https://developer.apple.com/library/archive/documentation/NetworkingInternet/Conceptual/RemoteNotificationsPG/Chapters/ApplePushService.html#//apple_ref/doc/uid/TP40008194-CH100) in [Local and Remote Notification Programming Guide](https://developer.apple.com/library/archive/documentation/NetworkingInternet/Conceptual/RemoteNotificationsPG/index.html#//apple_ref/doc/uid/TP40008194).

> **Note**
>
> If you don’t set any of the [`alertBody`](notificationinfo-swift.class/alertbody.md), [`soundName`](notificationinfo-swift.class/soundname.md), or [`shouldBadge`](notificationinfo-swift.class/shouldbadge.md) properties, CloudKit sends the push notification using a lower priority and doesn’t display any content to the user.

## Topics

### Creating Notification Information

- [`init(alertBody:alertLocalizationKey:alertLocalizationArgs:title:titleLocalizationKey:titleLocalizationArgs:subtitle:subtitleLocalizationKey:subtitleLocalizationArgs:alertActionLocalizationKey:alertLaunchImage:soundName:desiredKeys:shouldBadge:shouldSendContentAvailable:shouldSendMutableContent:category:collapseIDKey:)`](notificationinfo-swift.class/init(alertbody_alertlocalizationkey_alertlocalizationargs_title_titlelocalizationkey_titlelocalizationargs_subtitle_subt~25d13c.md) — Creates a notification with the specified values.

### Grouping Notifications

- [`category`](notificationinfo-swift.class/category.md) — The name of the action group that corresponds to this notification.
- [`collapseIDKey`](notificationinfo-swift.class/collapseidkey.md) — A value that the system uses to coalesce unseen push notifications.

### Displaying Badges

- [`shouldBadge`](notificationinfo-swift.class/shouldbadge.md) — A Boolean value that determines whether an app’s icon badge increments its value.

### Accessing the Notification Alert

- [`alertBody`](notificationinfo-swift.class/alertbody.md) — The text for the notification’s alert.
- [`alertLocalizationKey`](notificationinfo-swift.class/alertlocalizationkey.md) — The key that identifies the localized string for the notification’s alert.
- [`alertLocalizationArgs`](notificationinfo-swift.class/alertlocalizationargs.md) — The fields for building a notification’s alert.
- [`alertActionLocalizationKey`](notificationinfo-swift.class/alertactionlocalizationkey.md) — The key that identifies the localized string for the notification’s action.
- [`alertLaunchImage`](notificationinfo-swift.class/alertlaunchimage.md) — The filename of an image to use as a launch image.
- [`soundName`](notificationinfo-swift.class/soundname.md) — The filename of the sound file to play when a notification arrives.

### Accessing the Notification Info

- [`shouldSendContentAvailable`](notificationinfo-swift.class/shouldsendcontentavailable.md) — A Boolean value that indicates whether the push notification includes the content available flag.
- [`shouldSendMutableContent`](notificationinfo-swift.class/shouldsendmutablecontent.md) — A Boolean value that indicates whether the push notification sets the mutable content flag.

### Accessing the Record’s Data

- [`desiredKeys`](notificationinfo-swift.class/desiredkeys.md) — The names of fields to include in the push notification’s payload.

### Accessing the Notification Title

- [`title`](notificationinfo-swift.class/title.md) — The notification’s title.
- [`titleLocalizationKey`](notificationinfo-swift.class/titlelocalizationkey.md) — The key that identifies the localized string for the notification’s title.
- [`titleLocalizationArgs`](notificationinfo-swift.class/titlelocalizationargs.md) — The fields for building a notification’s title.

### Accessing the Notification Subtitle

- [`subtitle`](notificationinfo-swift.class/subtitle.md) — The notification’s subtitle.
- [`subtitleLocalizationKey`](notificationinfo-swift.class/subtitlelocalizationkey.md) — The key that identifies the localized string for the notification’s subtitle.
- [`subtitleLocalizationArgs`](notificationinfo-swift.class/subtitlelocalizationargs.md) — The fields for building a notification’s subtitle.

### Initializers

- [`init(coder:)`](notificationinfo-swift.class/init(coder_)~4dd5ba.md)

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

### Specifying the Push Notification Data

- [`notificationInfo`](notificationinfo-swift.property.md) — The configuration for a subscription’s push notifications.
