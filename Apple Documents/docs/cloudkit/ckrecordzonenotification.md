---
title: "CKRecordZoneNotification"
path: /documentation/cloudkit/ckrecordzonenotification
url: https://developer.apple.com/documentation/cloudkit/ckrecordzonenotification
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKRecordZoneNotification

*Class*

A notification that triggers when the contents of a record zone change.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class CKRecordZoneNotification
```

## Overview

A record zone subscription executes when a user, or in certain scenarios, CloudKit, modifies a record in that zone, for example, when a field’s value changes in a record. When CloudKit registers the change, it sends push notifications to the user’s devices to inform your app about the change. You can then fetch the changes and cache them on-device. When appropriate, CloudKit excludes the device where the change originates.

You configure a subscription’s notifications by setting its [`notificationInfo`](cksubscription/notificationinfo-swift.property.md) property. Do this before you save it to the server. A subscription generates either high-priority or medium-priority push notifications. CloudKit delivers medium-priority notifications to your app in the background. High-priority notifications are visual and the system displays them to the user. Visual notifications need the user’s permission. For more information, see [Asking permission to use notifications](../usernotifications/asking-permission-to-use-notifications.md).

A subscription uses [`CKSubscription.NotificationInfo`](cksubscription/notificationinfo-swift.class.md) to configure its notifications. For background delivery, set only its [`shouldSendContentAvailable`](cksubscription/notificationinfo-swift.class/shouldsendcontentavailable.md) property to [`true`](../swift/true.md). If you set any other property, CloudKit treats the notification as high-priority.

> **Note**
>
> To receive silent push notifications, add the Background Modes capability to your Xcode project, and select the “Background fetch” and “Remote notifications” options.

Don’t rely on push notifications for specific changes to records because the system can coalesce them. CloudKit can omit data to keep the notification’s payload size under the APNs size limit. Consider notifications an indication of remote changes. Use [`databaseScope`](ckrecordzonenotification/databasescope.md) to determine which database contains the changed record zone, and [`recordZoneID`](ckrecordzonenotification/recordzoneid.md) to determine which zone contains changed records. You can then fetch just those changes using [`CKFetchRecordZoneChangesOperation`](ckfetchrecordzonechangesoperation.md). A notification’s [`isPruned`](cknotification/ispruned.md) property is [`true`](../swift/true.md) if CloudKit omits data.

You don’t instantiate this class. Instead, implement [`application(_:didReceiveRemoteNotification:fetchCompletionHandler:)`](../uikit/uiapplicationdelegate/application(__didreceiveremotenotification_fetchcompletionhandler_)~dee8a8.md) in your app delegate. Initialize [`CKNotification`](cknotification.md) with the `userInfo` dictionary that CloudKit passes to the method. This returns an instance of the appropriate subclass. Use the [`notificationType`](cknotification/notificationtype-swift.property.md) property to determine the type. Then cast to that type to access type-specific properties and methods.

## Topics

### Getting the Record Zone ID

- [`recordZoneID`](ckrecordzonenotification/recordzoneid.md) — The ID of the record zone that has changes.

### Getting the Database Scope

- [`databaseScope`](ckrecordzonenotification/databasescope.md) — The type of database for the record zone.

## Relationships

### Inherits From

- [`CKNotification`](cknotification.md) — The abstract base class for CloudKit notifications.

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

### Record Zone Changes

- [`CKRecordZoneSubscription`](ckrecordzonesubscription.md) — A subscription that generates push notifications when CloudKit modifies records in a specific record zone.
- [`CKFetchRecordZoneChangesOperation`](ckfetchrecordzonechangesoperation.md) — An operation that fetches record zone changes.
