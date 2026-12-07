---
title: "NSMigrationStage"
path: /documentation/coredata/nsmigrationstage
url: https://developer.apple.com/documentation/coredata/nsmigrationstage
kind: class
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# NSMigrationStage

*Class*

An abstract base class for describing an individual stage of a migration.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
class NSMigrationStage
```

## Overview

> **Important**
>
>  Don’t create instances of [`NSMigrationStage`](nsmigrationstage.md). Instead, use a concrete subclass, such as [`NSLightweightMigrationStage`](nslightweightmigrationstage.md) or [`NSCustomMigrationStage`](nscustommigrationstage.md).

## Topics

### Describing the purpose

- [`label`](nsmigrationstage/label.md) — The textual description of the migration stage’s purpose.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSCustomMigrationStage`](nscustommigrationstage.md) — An object that enables you to participate in the migration between two versions of the same model.
- [`NSLightweightMigrationStage`](nslightweightmigrationstage.md) — An object that describes a series of models suitable for lightweight migration.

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
- [`NSCustomMigrationStage`](nscustommigrationstage.md) — An object that enables you to participate in the migration between two versions of the same model.
