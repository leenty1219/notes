---
title: "NSLightweightMigrationStage"
path: /documentation/coredata/nslightweightmigrationstage
url: https://developer.apple.com/documentation/coredata/nslightweightmigrationstage
kind: class
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# NSLightweightMigrationStage

*Class*

An object that describes a series of models suitable for lightweight migration.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
class NSLightweightMigrationStage
```

## Overview

Use [`NSLightweightMigrationStage`](nslightweightmigrationstage.md) when you have a series of models to migrate and those models are compatible with lightweight migrations. Instances of this class supplement your custom migration stages and help maintain a consistent stage order for the entire migration.

## Topics

### Creating a migration stage

- [`init(_:)`](nslightweightmigrationstage/init(__)~00a2b9.md) — Creates a lightweight migration stage with the specified version checksums.

### Accessing the checksums

- [`versionChecksums`](nslightweightmigrationstage/versionchecksums.md) — The array of version checksums.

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

- [`NSCustomMigrationStage`](nscustommigrationstage.md) — An object that enables you to participate in the migration between two versions of the same model.
- [`NSMigrationStage`](nsmigrationstage.md) — An abstract base class for describing an individual stage of a migration.
