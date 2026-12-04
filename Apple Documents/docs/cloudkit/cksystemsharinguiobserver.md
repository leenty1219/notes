---
title: "CKSystemSharingUIObserver"
path: /documentation/cloudkit/cksystemsharinguiobserver
url: https://developer.apple.com/documentation/cloudkit/cksystemsharinguiobserver
kind: class
module: CloudKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# CKSystemSharingUIObserver

*Class*

An object the system uses to monitor changes in sharing.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class CKSystemSharingUIObserver
```

## Overview

Initialize a `CKSystemSharingUIObserver` instance with your [`CKContainer`](ckcontainer.md) when preparing to share an item using the share sheet. Use your implementation to update the local state of a shared item when your app receives a [`CKShare`](ckshare.md), or to delete a locally cached share when the system notifies your app about a share deletion.

The system only propagates changes on the local device using `CKSystemSharingUIObserver`. The system doesn’t notify your app about any remote changes on the server. For more information about how to keep your local cache in sync with remote changes, see [Remote Records](remote-records.md).

## Topics

### Creating a sharing observer

- [`init(container:)`](cksystemsharinguiobserver/init(container_)~ae4832.md) — Creates and initializes an observer using the provided container.

### Accessing sharing blocks

- [`systemSharingUIDidSaveShareBlock`](cksystemsharinguiobserver/systemsharinguididsaveshareblock-8c9vi.md) — A callback block the system invokes after the success or failure of a share save by the system sharing UI.
- [`systemSharingUIDidStopSharingBlock`](cksystemsharinguiobserver/systemsharinguididstopsharingblock-7nmiw.md) — A callback block the system invokes after the success or failure of a share delete by the system sharing UI.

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Collaboration

- [Sharing CloudKit Data with Other iCloud Users](sharing-cloudkit-data-with-other-icloud-users.md) — Create and share private CloudKit data with other users by implementing the sharing UI.
- [Sharing Core Data objects between iCloud users](../coredata/sharing-core-data-objects-between-icloud-users.md) — Use Core Data and CloudKit to synchronize data between devices of an iCloud user and share data between different iCloud users.
- [`CKShare`](ckshare.md) — A specialized record type that manages a collection of shared records.
- [`CKShareTransferRepresentation`](cksharetransferrepresentation.md) — A transfer representation the system uses to share an item.
- [`CKAllowedSharingOptions`](ckallowedsharingoptions.md) — An object that controls participant access and permission options.
- [`UICloudSharingController`](../uikit/uicloudsharingcontroller.md) — A view controller that presents standard screens for adding and removing people from a CloudKit share record.
- [`CKSharingSupported`](../bundleresources/information-property-list/cksharingsupported.md) — A Boolean value that indicates your app supports CloudKit Sharing.
