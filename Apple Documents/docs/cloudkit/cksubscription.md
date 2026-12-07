---
title: "CKSubscription"
path: /documentation/cloudkit/cksubscription
url: https://developer.apple.com/documentation/cloudkit/cksubscription
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKSubscription

*Class*

An abstract base class for subscriptions.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class CKSubscription
```

## Overview

A subscription acts like a persistent query on the server that can track the creation, deletion, and modification of records. When changes occur, they trigger the delivery of push notifications so that your app can respond appropriately.

Subscriptions don’t become active until you save them to the server and the server has time to index them. To save a subscription, use an instance of [`CKModifySubscriptionsOperation`](ckmodifysubscriptionsoperation.md) or the [`save(_:completionHandler:)`](ckdatabase/save(__completionhandler_)-9pona~6c00b8.md) method of [`CKDatabase`](ckdatabase.md). To cancel a subscription, delete the corresponding subscription from the server.

> **Note**
>
> You don’t need to enable push notifications for the app’s explicit App ID in your developer account at [developer.apple.com](https://developer.apple.com) to receive subscription notifications. Xcode automatically adds the APNs entitlement to your entitlement file when you enable CloudKit. To learn about enabling CloudKit, see [Enabling CloudKit in Your App](https://developer.apple.com/library/archive/documentation/DataManagement/Conceptual/CloudKitQuickStart/EnablingiCloudandConfiguringCloudKit/EnablingiCloudandConfiguringCloudKit.html#//apple_ref/doc/uid/TP40014987-CH2).

Most of a subscription’s configuration happens at initialization time. You must, however, specify how to deliver push notifications to the user’s device. Use the [`notificationInfo`](cksubscription/notificationinfo-swift.property.md) property to configure the delivery options. You must save the subscription before the changes take effect.

> **Note**
>
> Create subscriptions in the development environment first and then promote them to production. Attempting to create a subscription directly in the production environment results in an error.

### Handling the Resulting Push Notifications

When CloudKit modifies a record and triggers a subscription, the server sends push notifications to all devices with that subscription except for the one that makes the original changes. For subscription-based push notifications, the server can add data to the notification payload that indicates the condition that triggers the notification. In the [`application(_:didReceiveRemoteNotification:fetchCompletionHandler:)`](../uikit/uiapplicationdelegate/application(__didreceiveremotenotification_fetchcompletionhandler_)~dee8a8.md) method of your app delegate, create a [`CKNotification`](cknotification.md) object from the provided `userInfo` dictionary. You can then query it for the information that’s relevant to the notification.

In addition to sending a record ID with a push notification, you can ask the server to send a limited amount of data from the record that triggers the notification. Use the [`desiredKeys`](cksubscription/notificationinfo-swift.class/desiredkeys.md) property of the object you assign to [`notificationInfo`](cksubscription/notificationinfo-swift.property.md) to specify the keys to include.

APNs limits the size of a push notification’s payload and CloudKit may omit keys and other pieces of data to keep the payload’s size under that limit. If this happens, you can fetch the entire payload from the server using an instance of `CKFetchNotificationChangesOperation`. This operation provides instances of [`CKQueryNotification`](ckquerynotification.md) or [`CKRecordZoneNotification`](ckrecordzonenotification.md), which contain information about the push notifications that CloudKit delivers to your app.

## Topics

### Specifying the Push Notification Data

- [`notificationInfo`](cksubscription/notificationinfo-swift.property.md) — The configuration for a subscription’s push notifications.
- [`CKSubscription.NotificationInfo`](cksubscription/notificationinfo-swift.class.md) — An object that describes the configuration of a subscription’s push notifications.

### Accessing the Subscription Metadata

- [`subscriptionID`](cksubscription/subscriptionid-6fp3j.md) — The subscription’s unique identifier.
- [`CKSubscription.ID`](cksubscription/id.md) — A type that represents a subscription’s identifier.
- [`subscriptionType`](cksubscription/subscriptiontype-swift.property.md) — The behavior that a subscription provides.
- [`CKSubscription.SubscriptionType`](cksubscription/subscriptiontype-swift.enum.md) — Constants that identify a subscription’s behavior.

### Initializers

- [`init(coder:)`](cksubscription/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CKDatabaseSubscription`](ckdatabasesubscription.md) — A subscription that generates push notifications when CloudKit modifies records in a database.
- [`CKQuerySubscription`](ckquerysubscription.md) — A subscription that generates push notifications when CloudKit modifies records that match a predicate.
- [`CKRecordZoneSubscription`](ckrecordzonesubscription.md) — A subscription that generates push notifications when CloudKit modifies records in a specific record zone.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Base Objects

- [`CKNotification`](cknotification.md) — The abstract base class for CloudKit notifications.
- [`CKDatabaseOperation`](ckdatabaseoperation.md) — The abstract base class for operations that act upon databases in CloudKit.
