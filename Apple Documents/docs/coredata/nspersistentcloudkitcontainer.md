---
title: "NSPersistentCloudKitContainer"
path: /documentation/coredata/nspersistentcloudkitcontainer
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainer
kind: class
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NSPersistentCloudKitContainer

*Class*

A container that encapsulates the Core Data stack in your app, and mirrors select persistent stores to a CloudKit private database.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class NSPersistentCloudKitContainer
```

## Mentioned in

- [Setting Up Core Data with CloudKit](setting-up-core-data-with-cloudkit.md)
- [Mirroring a Core Data store with CloudKit](mirroring-a-core-data-store-with-cloudkit.md)
- [Reading CloudKit Records for Core Data](reading-cloudkit-records-for-core-data.md)

## Overview

[`NSPersistentCloudKitContainer`](nspersistentcloudkitcontainer.md) is a subclass of [`NSPersistentContainer`](nspersistentcontainer.md) capable of managing both CloudKit-backed and noncloud stores.

By default, [`NSPersistentCloudKitContainer`](nspersistentcloudkitcontainer.md) contains a single store description, which Core Data assigns to the first CloudKit container identifier in an app’s entitlements. Use [`NSPersistentCloudKitContainerOptions`](nspersistentcloudkitcontaineroptions.md) to customize this behavior or create additional store descriptions with backing by different containers.

For more information about setting up multiple stores, see [Setting Up Core Data with CloudKit](setting-up-core-data-with-cloudkit.md).

## Topics

### Checking Permissions

- [`canUpdateRecord(forManagedObjectWith:)`](nspersistentcloudkitcontainer/canupdaterecord(formanagedobjectwith_)~50971b.md) — Returns a Boolean value that indicates whether the user can modify the managed object’s underlying CloudKit record.
- [`canDeleteRecord(forManagedObjectWith:)`](nspersistentcloudkitcontainer/candeleterecord(formanagedobjectwith_)~10aa14.md) — Returns a Boolean value that indicates whether the user can delete the managed object’s underlying CloudKit record.
- [`canModifyManagedObjects(in:)`](nspersistentcloudkitcontainer/canmodifymanagedobjects(in_)~a76ba4.md) — Returns a Boolean value that indicates whether the user can modify the specified persistent store.

### Sharing Objects

- [Accepting Share Invitations in a SwiftUI App](accepting-share-invitations-in-a-swiftui-app.md) — Adapt your app to use UIKit’s application and scene delegates so it can process CloudKit share invitations.

### Promoting Your Schema

- [`initializeCloudKitSchema(options:)`](nspersistentcloudkitcontainer/initializecloudkitschema(options_)~6931c4.md) — Creates the CloudKit schema for all stores in the container that manage a CloudKit database.
- [`NSPersistentCloudKitContainerSchemaInitializationOptions`](nspersistentcloudkitcontainerschemainitializationoptions.md) — Options that control the behavior when promoting the container’s schema to CloudKit.

### Monitoring Container Events

- [`NSPersistentCloudKitContainer.Event`](nspersistentcloudkitcontainer/event.md) — An object that represents activity in a persistent CloudKit container.
- [`NSPersistentCloudKitContainer.EventType`](nspersistentcloudkitcontainer/eventtype.md) — The type of event in a persistent CloudKit container, either setup, import, or export.
- [`NSPersistentCloudKitContainerEventRequest`](nspersistentcloudkitcontainereventrequest.md) — A request to fetch setup, import, or export events in a persistent CloudKit container.
- [`NSPersistentCloudKitContainerEventResult`](nspersistentcloudkitcontainereventresult.md) — The result of a request to fetch persistent CloudKit container events.
- [`eventChangedNotification`](nspersistentcloudkitcontainer/eventchangednotification.md) — A notification that contains details about an event in a persistent CloudKit container.
- [`eventNotificationUserInfoKey`](nspersistentcloudkitcontainer/eventnotificationuserinfokey.md) — The user info dictionary key for the persistent CloudKit container event.

### Structures

- [`NSPersistentCloudKitContainer.EventChangedMessage`](nspersistentcloudkitcontainer/eventchangedmessage.md) — Posted when a CloudKit event occurs on the CloudKit private serial queue.

## Relationships

### Inherits From

- [`NSPersistentContainer`](nspersistentcontainer.md) — A container that encapsulates the Core Data stack in your app.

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

### CloudKit mirroring

- [Mirroring a Core Data store with CloudKit](mirroring-a-core-data-store-with-cloudkit.md) — Back user interfaces with a local replica of a CloudKit private database.
- [Synchronizing a local store to the cloud](synchronizing-a-local-store-to-the-cloud.md) — Share data between a user’s devices and other iCloud users.
- [`NSPersistentCloudKitContainerOptions`](nspersistentcloudkitcontaineroptions.md) — An object that customizes how a store description aligns with a CloudKit database.
- [Sharing Core Data objects between iCloud users](sharing-core-data-objects-between-icloud-users.md) — Use Core Data and CloudKit to synchronize data between devices of an iCloud user and share data between different iCloud users.
