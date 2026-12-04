---
title: "NSManagedObjectModelReference"
path: /documentation/coredata/nsmanagedobjectmodelreference
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodelreference
kind: class
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# NSManagedObjectModelReference

*Class*

An object that describes a specific version of an object model.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
class NSManagedObjectModelReference
```

## Topics

### Creating a reference

- [`init(model:versionChecksum:)`](nsmanagedobjectmodelreference/init(model_versionchecksum_)~ff84e1.md) — Creates an object model reference for the specified model.
- [`init(fileURL:versionChecksum:)`](nsmanagedobjectmodelreference/init(fileurl_versionchecksum_)~a74718.md) — Creates an object model reference for the model at the specified file URL.
- [`init(name:in:versionChecksum:)`](nsmanagedobjectmodelreference/init(name_in_versionchecksum_)~a123a3.md) — Creates an object model reference for the named model in the specified bundle.
- [`init(entityVersionHashes:in:versionChecksum:)`](nsmanagedobjectmodelreference/init(entityversionhashes_in_versionchecksum_)~17ecf4.md) — Creates an object model reference with the entities corresponding to the specified entity version hashes.

### Resolving the model object

- [`resolvedModel`](nsmanagedobjectmodelreference/resolvedmodel.md) — The resolved object model.
- [`versionChecksum`](nsmanagedobjectmodelreference/versionchecksum.md) — The version checksum of the resolved model.

### Initializers

- [`init(entityVersionHashes:inBundle:versionChecksum:)`](nsmanagedobjectmodelreference/init(entityversionhashes_inbundle_versionchecksum_)~bbf126.md)
- [`init(name:inBundle:versionChecksum:)`](nsmanagedobjectmodelreference/init(name_inbundle_versionchecksum_)~1b28bd.md)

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

### Creating a custom migration stage

- [`init(migratingFrom:to:)`](nscustommigrationstage/init(migratingfrom_to_)~266efa.md) — Creates a custom migration stage with the specified source and destination model references.
