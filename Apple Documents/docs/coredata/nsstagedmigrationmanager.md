---
title: "NSStagedMigrationManager"
path: /documentation/coredata/nsstagedmigrationmanager
url: https://developer.apple.com/documentation/coredata/nsstagedmigrationmanager
kind: class
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# NSStagedMigrationManager

*Class*

An object that handles the migration event loop and provides access to the migrating persistent store.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
class NSStagedMigrationManager
```

## Overview

A staged migration manager contains the individual stages of a migration and applies those stages, in the order you specify, when that migration runs. The manager handles the migration’s event loop, and provides access to the migrating store through its [`container`](nsstagedmigrationmanager/container.md) property. Stages can be custom, which enables you to perform tasks immediately before and after a stage runs, or lightweight, which supplements custom stages with those that Core Data can invoke automatically because they’re already compatible with lightweight migrations.

Use [`NSPersistentStoreStagedMigrationManagerOptionKey`](nspersistentstorestagedmigrationmanageroptionkey.md) to include an instance of [`NSStagedMigrationManager`](nsstagedmigrationmanager.md) in your persistent store’s options dictionary, as the following example shows:

```swift
// Create a migration manager with the required stages.
let manager = NSStagedMigrationManager(stages)

let options = [
    // Enable lightweight migrations for this store.
    NSMigratePersistentStoresAutomaticallyOption: true,
    NSInferMappingModelAutomaticallyOption: true
    // Specify the migration manager to use with this store.
    NSPersistentStoreStagedMigrationManagerOptionKey: manager 
]

// Add the store to the persistent store coordinator.        
let store = coordinator.addPersistentStore(
    type: .sqlite,
    at: storeURL,
    options: options
)
```

## Topics

### Creating a migration manager

- [`init(_:)`](nsstagedmigrationmanager/init(__)~00a2b9.md) — Creates a migration manager with the specified stages.

### Accessing the persistent container

- [`container`](nsstagedmigrationmanager/container.md) — The container that provides access to the migrating persistent store.

### Accessing the stages

- [`stages`](nsstagedmigrationmanager/stages.md) — The migration stages.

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

### Migration staging

- [`NSPersistentStoreStagedMigrationManagerOptionKey`](nspersistentstorestagedmigrationmanageroptionkey.md) — The key for specifying your staged migration manager.
