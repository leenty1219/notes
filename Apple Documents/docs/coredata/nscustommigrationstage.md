---
title: "NSCustomMigrationStage"
path: /documentation/coredata/nscustommigrationstage
url: https://developer.apple.com/documentation/coredata/nscustommigrationstage
kind: class
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# NSCustomMigrationStage

*Class*

An object that enables you to participate in the migration between two versions of the same model.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
class NSCustomMigrationStage
```

## Overview

Use [`NSCustomMigrationStage`](nscustommigrationstage.md) when you have two versions of a model that Core Data can’t automatically migrate. Custom migration stages enable you to participate in the migration process by assigning handlers that the stage invokes before and after it runs. The handlers provide an opportunity to prepare the persistent store’s data for the upcoming changes before the stage runs, and perform any cleanup tasks afterward.

For example, to support a migration that changes an optional attribute to be nonoptional, you might assign a handler to the stage’s [`willMigrateHandler`](nscustommigrationstage/willmigratehandler-5wead.md) property that sets any `nil` instances of that attribute to a default value, thereby ensuring the migration succeeds. To access the store you’re migrating, use the [`container`](nsstagedmigrationmanager/container.md) property of the migration manager that Core Data provides to every handler.

## Topics

### Creating a custom migration stage

- [`init(migratingFrom:to:)`](nscustommigrationstage/init(migratingfrom_to_)~266efa.md) — Creates a custom migration stage with the specified source and destination model references.
- [`NSManagedObjectModelReference`](nsmanagedobjectmodelreference.md) — An object that describes a specific version of an object model.

### Accessing model references

- [`currentModel`](nscustommigrationstage/currentmodel.md) — The reference that represents the migration’s source model.
- [`nextModel`](nscustommigrationstage/nextmodel.md) — The reference that represents the migration’s destination model.

### Assigning event handlers

- [`willMigrateHandler`](nscustommigrationstage/willmigratehandler-5wead.md) — The handler to execute before the stage runs.
- [`didMigrateHandler`](nscustommigrationstage/didmigratehandler-2zbss.md) — The handler to execute after the stage runs.

## Relationships

### Inherits From

- [`NSMigrationStage`](nsmigrationstage.md) — An abstract base class for describing an individual stage of a migration.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Migration stages

- [`NSLightweightMigrationStage`](nslightweightmigrationstage.md) — An object that describes a series of models suitable for lightweight migration.
- [`NSMigrationStage`](nsmigrationstage.md) — An abstract base class for describing an individual stage of a migration.
