---
title: "HKPrescriptionType"
path: /documentation/healthkit/hkprescriptiontype
url: https://developer.apple.com/documentation/healthkit/hkprescriptiontype
kind: class
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# HKPrescriptionType

*Class*

A type that identifies samples that store a prescription.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
class HKPrescriptionType
```

## Overview

The [`HKPrescriptionType`](hkprescriptiontype.md) class is a concrete subclass of the [`HKSampleType`](hksampletype.md) class. To create a vision prescription type instances, use the [`visionPrescriptionType()`](hkobjecttype/visionprescriptiontype().md) convenience method.

Use this data type to request permission to save vision prescriptions to the HealthKit store.

```swift
// Create the prescription data type.
let visionPrescriptionType = HKObjectType.visionPrescriptionType()


// Request authorization to save vision prescription samples.
store.requestAuthorization(toShare: [visionPrescriptionType],
                           read: []) { success, error in
    if let error {
        // Handle errors here.
        fatalError("*** An error occurred while requesting permission: \(error.localizedDescription) ***")
    }
}
```

> **Note**
>
> Important Vision prescription samples require per-object authorization. Requesting authorization to read these samples using [`requestAuthorization(toShare:read:)`](hkhealthstore/requestauthorization(toshare_read_)~7d20e3.md) fails with an error. Instead, use [`requestPerObjectReadAuthorization(for:predicate:completion:)`](hkhealthstore/requestperobjectreadauthorization(for_predicate_completion_)~08d84a.md) to request authorization before querying for samples.

## Relationships

### Inherits From

- [`HKSampleType`](hksampletype.md) — An abstract superclass for all classes that identify a specific type of sample when working with the HealthKit store.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Vision prescriptions

- [`HKVisionPrescription`](hkvisionprescription.md) — A sample that stores a vision prescription.
- [`HKGlassesPrescription`](hkglassesprescription.md) — A sample that stores a prescription for glasses.
- [`HKContactsPrescription`](hkcontactsprescription.md) — A sample that store a prescription for contacts.
- [`HKGlassesLensSpecification`](hkglasseslensspecification.md) — An object that contains the glasses prescription data for one eye.
- [`HKContactsLensSpecification`](hkcontactslensspecification.md) — An object that contains the contacts prescription data for one eye.
- [`HKLensSpecification`](hklensspecification.md) — An abstract superclass for lens specifications.
- [`HKVisionPrism`](hkvisionprism.md) — Prescription data for eye alignment.
