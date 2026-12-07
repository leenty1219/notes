---
title: "HKVisionPrism"
path: /documentation/healthkit/hkvisionprism
url: https://developer.apple.com/documentation/healthkit/hkvisionprism
kind: class
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# HKVisionPrism

*Class*

Prescription data for eye alignment.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
class HKVisionPrism
```

## Overview

To include prism information in a glasses prescription, start by creating an [`HKVisionPrism`](hkvisionprism.md) object.

```swift
// The correction for eye alignment.
let prismQuantity = HKQuantity(unit: .prismDiopter(), doubleValue: +0.25)
let angle = HKQuantity(unit: .degreeAngle(), doubleValue: 15.0)
let prism = HKVisionPrism(amount: prismQuantity,
                          angle: angle,
                          eye: .right)
```

Then, pass this value to the [`HKGlassesLensSpecification`](hkglasseslensspecification.md)’s initializer.

```swift
// The prescription for the right eye.
let glassesRightEye = HKGlassesLensSpecification(sphere: sphere,
                                                 cylinder: cylinder,
                                                 axis: axis,
                                                 addPower: addPower,
                                                 vertexDistance: vertexDistance,
                                                 prism: prism,
                                                 farPupillaryDistance: farDistance,
                                                 nearPupillaryDistance: nearDistance)
```

Finally, create the glasses prescription and save it to the HealthKit store.

```swift
// The glasses prescription.
let prescription = HKGlassesPrescription(rightEyeSpecification: glassesRightEye,
                                               leftEyeSpecification: glassesLeftEye,
                                               dateIssued: dateIssued,
                                               expirationDate: expirationDate,
                                               device: HKDevice.local(),
                                               metadata: nil)
// Save the sample to the HealthKit store.
do {
    try await store.save(prescription)
} catch {
    // Handle the error here.
    fatalError("*** An error occurred while saving the prescription sample to the HealthKit store \(error.localizedDescription) ***")
}
```

## Topics

### Creating vision prism objects

- [`init(amount:angle:eye:)`](hkvisionprism/init(amount_angle_eye_)~d5299c.md) — Creates a new vision prism object, using a single quantity and an alignment angle.
- [`init(verticalAmount:verticalBase:horizontalAmount:horizontalBase:eye:)`](hkvisionprism/init(verticalamount_verticalbase_horizontalamount_horizontalbase_eye_)~8e2085.md) — Creates a new vision prism object that separates the correction strength into horizontal and vertical components.

### Accessing lens specification data

- [`eye`](hkvisionprism/eye.md) — A value indicating which eye the correction applies to.
- [`HKVisionEye`](hkvisioneye.md) — A value that specifies the eye for a vision prescription.
- [`amount`](hkvisionprism/amount.md) — The strength of the correction.
- [`angle`](hkvisionprism/angle.md) — The orientation of the adjustment.
- [`horizontalAmount`](hkvisionprism/horizontalamount.md) — The strength of the horizontal correction.
- [`horizontalBase`](hkvisionprism/horizontalbase.md) — The orientation of the horizontal portion of the correction.
- [`verticalAmount`](hkvisionprism/verticalamount.md) — The strength of the vertical correction.
- [`verticalBase`](hkvisionprism/verticalbase.md) — The orientation of the vertical portion of the correction.
- [`HKPrismBase`](hkprismbase.md) — The orientation of the prism correction, represented by the location of the prism’s base (the thickest part of the prism).

### Initializers

- [`init(coder:)`](hkvisionprism/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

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
- [`HKPrescriptionType`](hkprescriptiontype.md) — A type that identifies samples that store a prescription.
