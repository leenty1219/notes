---
title: "NSPersistentContainer"
path: /documentation/coredata/nspersistentcontainer
url: https://developer.apple.com/documentation/coredata/nspersistentcontainer
kind: class
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# NSPersistentContainer

*Class*

A container that encapsulates the Core Data stack in your app.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class NSPersistentContainer
```

## Mentioned in

- [Setting up a Core Data stack manually](setting-up-a-core-data-stack-manually.md)
- [Setting Up Core Data with CloudKit](setting-up-core-data-with-cloudkit.md)
- [Setting up a Core Data stack](setting-up-a-core-data-stack.md)
- [Using Core Data in the background](using-core-data-in-the-background.md)

## Overview

NSPersistentContainer simplifies the creation and management of the Core Data stack by handling the creation of the managed object model ([`NSManagedObjectModel`](nsmanagedobjectmodel.md)), persistent store coordinator ([`NSPersistentStoreCoordinator`](nspersistentstorecoordinator.md)), and the managed object context ([`NSManagedObjectContext`](nsmanagedobjectcontext.md)).

## Topics

### Creating a Container

- [`init(name:)`](nspersistentcontainer/init(name_)~532708.md) — Creates a container with the specified name.
- [`init(name:managedObjectModel:)`](nspersistentcontainer/init(name_managedobjectmodel_)~9dc919.md) — Create a container with the specified name and managed object model.

### Getting the Container’s Configuration

- [`managedObjectModel`](nspersistentcontainer/managedobjectmodel.md) — The container’s managed object model.
- [`name`](nspersistentcontainer/name.md) — The container’s name.
- [`persistentStoreCoordinator`](nspersistentcontainer/persistentstorecoordinator.md) — The container’s persistent store coordinator.

### Accessing the Default Directory

- [`defaultDirectoryURL`](nspersistentcontainer/defaultdirectoryurl-swift.type.property.md) — The location of the directory that contains the persistent stores.
- [`defaultDirectoryURL()`](nspersistentcontainer/defaultdirectoryurl().md) — Returns the location of the directory that contains the persistent stores.

### Managing Persistent Stores

- [`persistentStoreDescriptions`](nspersistentcontainer/persistentstoredescriptions.md) — The descriptions of the container’s persistent stores.
- [`loadPersistentStores(completionHandler:)`](nspersistentcontainer/loadpersistentstores(completionhandler_)~3d9c85.md) — Loads the persistent stores.

### Acquiring Contexts

- [`newBackgroundContext()`](nspersistentcontainer/newbackgroundcontext().md) — Returns a new managed object context that executes on a private queue.
- [`viewContext`](nspersistentcontainer/viewcontext.md) — The main queue’s managed object context.

### Performing Background Tasks

- [`performBackgroundTask(_:)`](nspersistentcontainer/performbackgroundtask(__)-39sch~908ab7.md) — Executes a closure on a private queue using an ephemeral managed object context.
- [`performBackgroundTask(_:)`](nspersistentcontainer/performbackgroundtask(__)-25nok~abb1c6.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSPersistentCloudKitContainer`](nspersistentcloudkitcontainer.md) — A container that encapsulates the Core Data stack in your app, and mirrors select persistent stores to a CloudKit private database.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
