---
title: "HKLensSpecification"
path: /documentation/healthkit/hklensspecification
url: https://developer.apple.com/documentation/healthkit/hklensspecification
kind: class
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# HKLensSpecification

*Class*

An abstract superclass for lens specifications.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
class HKLensSpecification
```

## Overview

Don’t instantiate this class directly. Instead, use one of its concrete subclasses: [`HKGlassesLensSpecification`](hkglasseslensspecification.md) or [`HKContactsLensSpecification`](hkcontactslensspecification.md).

## Topics

### Accessing lens specification data

- [`sphere`](hklensspecification/sphere.md) — The correction for farsightedness.
- [`cylinder`](hklensspecification/cylinder.md) — Part of the correction for astigmatism that measures the strength of the correction.
- [`axis`](hklensspecification/axis.md) — Part of the correction for astigmatism that measures the orientation fo the correction.
- [`addPower`](hklensspecification/addpower.md) — The correction for nearsightedness.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`HKContactsLensSpecification`](hkcontactslensspecification.md) — An object that contains the contacts prescription data for one eye.
- [`HKGlassesLensSpecification`](hkglasseslensspecification.md) — An object that contains the glasses prescription data for one eye.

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

### Vision prescriptions

- [`HKVisionPrescription`](hkvisionprescription.md) — A sample that stores a vision prescription.
- [`HKGlassesPrescription`](hkglassesprescription.md) — A sample that stores a prescription for glasses.
- [`HKContactsPrescription`](hkcontactsprescription.md) — A sample that store a prescription for contacts.
- [`HKGlassesLensSpecification`](hkglasseslensspecification.md) — An object that contains the glasses prescription data for one eye.
- [`HKContactsLensSpecification`](hkcontactslensspecification.md) — An object that contains the contacts prescription data for one eye.
- [`HKVisionPrism`](hkvisionprism.md) — Prescription data for eye alignment.
- [`HKPrescriptionType`](hkprescriptiontype.md) — A type that identifies samples that store a prescription.
