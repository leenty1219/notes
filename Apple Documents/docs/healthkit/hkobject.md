---
title: "HKObject"
path: /documentation/healthkit/hkobject
url: https://developer.apple.com/documentation/healthkit/hkobject
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKObject

*Class*

A piece of data that can be stored inside the HealthKit store.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKObject
```

## Mentioned in

- [About the HealthKit framework](about-the-healthkit-framework.md)

## Overview

The `HKObject` class is an abstract class. You should never instantiate a `HKObject` object directly. Instead, always work with one of its concrete subclasses: [`HKCategorySample`](hkcategorysample.md), [`HKQuantitySample`](hkquantitysample.md), [`HKCorrelation`](hkcorrelation.md), or [`HKWorkout`](hkworkout.md).

HealthKit objects are all immutable. With a few exceptions (such as the object’s source revision), the object’s properties are set when the object is first created and they cannot change.

## Topics

### Accessing Properties

- [`uuid`](hkobject/uuid.md) — The universally unique identifier (UUID) for this HealthKit object.
- [`metadata`](hkobject/metadata.md) — The metadata for this HealthKit object.
- [`device`](hkobject/device.md) — The device that generated the data for this object.
- [`sourceRevision`](hkobject/sourcerevision.md) — The app or device that created this object.
- [`source`](hkobject/source.md) — A HealthKit source, representing the app or device that created this object. *(deprecated)*

### Specifying Predicate Key Paths

- [`HKPredicateKeyPathUUID`](hkpredicatekeypathuuid.md) — The key path for accessing the object’s UUID inside a predicate format string.
- [`HKPredicateKeyPathMetadata`](hkpredicatekeypathmetadata.md) — The key path for accessing the object’s metadata dictionary inside a predicate format string.

### Initializers

- [`init(coder:)`](hkobject/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`HKSample`](hksample.md) — A HealthKit sample represents a piece of data associated with a start and end time.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Abstract superclasses

- [`HKQuantitySample`](hkquantitysample.md) — A sample that represents a quantity, including the value and the units.
- [`HKSample`](hksample.md) — A HealthKit sample represents a piece of data associated with a start and end time.
