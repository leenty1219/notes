---
title: "NSPersistentCloudKitContainerOptions"
path: /documentation/coredata/nspersistentcloudkitcontaineroptions
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontaineroptions
kind: class
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NSPersistentCloudKitContainerOptions

*Class*

An object that customizes how a store description aligns with a CloudKit database.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class NSPersistentCloudKitContainerOptions
```

## Mentioned in

- [Creating a Core Data Model for CloudKit](creating-a-core-data-model-for-cloudkit.md)
- [Setting Up Core Data with CloudKit](setting-up-core-data-with-cloudkit.md)

## Overview

Use [`NSPersistentCloudKitContainerOptions`](nspersistentcloudkitcontaineroptions.md) to customize the behavior of an [`NSPersistentCloudKitContainer`](nspersistentcloudkitcontainer.md) or to create additional store descriptions that sync to other containers.

For more information about setting up multiple stores, see [Setting Up Core Data with CloudKit](setting-up-core-data-with-cloudkit.md).

## Topics

### Creating Container Options

- [`init(containerIdentifier:)`](nspersistentcloudkitcontaineroptions/init(containeridentifier_)~fb9087.md) — Initializes container options using the given CloudKit container identifier.
- [`containerIdentifier`](nspersistentcloudkitcontaineroptions/containeridentifier.md) — The identifier of the CloudKit container associated with a given store description.
- [`databaseScope`](nspersistentcloudkitcontaineroptions/databasescope-4c72t.md) — The database scope — public, private, or shared — to use for a specified store in a persistent CloudKit container.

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

### CloudKit mirroring

- [Mirroring a Core Data store with CloudKit](mirroring-a-core-data-store-with-cloudkit.md) — Back user interfaces with a local replica of a CloudKit private database.
- [Synchronizing a local store to the cloud](synchronizing-a-local-store-to-the-cloud.md) — Share data between a user’s devices and other iCloud users.
- [`NSPersistentCloudKitContainer`](nspersistentcloudkitcontainer.md) — A container that encapsulates the Core Data stack in your app, and mirrors select persistent stores to a CloudKit private database.
- [Sharing Core Data objects between iCloud users](sharing-core-data-objects-between-icloud-users.md) — Use Core Data and CloudKit to synchronize data between devices of an iCloud user and share data between different iCloud users.
