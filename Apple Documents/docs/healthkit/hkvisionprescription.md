---
title: "HKVisionPrescription"
path: /documentation/healthkit/hkvisionprescription
url: https://developer.apple.com/documentation/healthkit/hkvisionprescription
kind: class
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# HKVisionPrescription

*Class*

A sample that stores a vision prescription.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
class HKVisionPrescription
```

## Overview

Use this class to create an image-only prescription. Here, you attach the prescription as an image or PDF to a simple sample. The sample contains only basic information about the prescription, such as the issue and expiration dates. To see the prescription data, people must view the attached image or PDF.

> **Important**
>
>  Some regions may require an image of the original prescription to validate the prescription record.

To create an image-only prescription, start by creating an [`HKVisionPrescription`](hkvisionprescription.md) sample object.

```swift
// Create a minimal prescription sample that just holds an image attachment.
let prescription = HKVisionPrescription(type: .glasses,
                                        dateIssued: Date(),
                                        expirationDate: nil,
                                        device: HKDevice.local(),
                                        metadata: nil)
```

Next, save the sample to the HealthKit store.

```swift
// Save the sample to the HealthKit store.
do {
    try await store.save(prescription)
} catch {
    // Handle the error here.
    fatalError("*** An error occurred while saving the prescription sample to the HealthKit store \(error.localizedDescription) ***")
}
```

Then, you can attach the image or PDF to the sample.

```swift
// Get the attachment store.
let attachmentStore = HKAttachmentStore(healthStore: store)

// Attach the image to the sample.
do {
    _ = try await attachmentStore.addAttachment(to: prescription,
                                                name: "Glasses Prescription",
                                                contentType: type,
                                                url: url)
} catch {
    // Handle the error.
    fatalError("*** An error occurred while attaching the image: \(error.localizedDescription) ***")
}
```

For more information about adding images or pdfs as attachments, see [`HKAttachmentStore`](hkattachmentstore.md). To create a vision prescription sample that contains the full data for the prescription, use [`HKGlassesPrescription`](hkglassesprescription.md) or [`HKContactsPrescription`](hkcontactsprescription.md) instead.

## Topics

### Creating vision prescription samples

- [`init(type:dateIssued:expirationDate:device:metadata:)`](hkvisionprescription/init(type_dateissued_expirationdate_device_metadata_)~593cff.md) — Creates a new vision prescription sample.

### Accessing the prescription data

- [`prescriptionType`](hkvisionprescription/prescriptiontype.md) — The type of vision prescription.
- [`HKVisionPrescriptionType`](hkvisionprescriptiontype.md) — The type of vision prescription, for example a prescription for glasses or for contacts.
- [`dateIssued`](hkvisionprescription/dateissued.md) — The date when the doctor issued the prescription.
- [`expirationDate`](hkvisionprescription/expirationdate.md) — The date when the prescription expires.

## Relationships

### Inherits From

- [`HKSample`](hksample.md) — A HealthKit sample represents a piece of data associated with a start and end time.

### Inherited By

- [`HKContactsPrescription`](hkcontactsprescription.md) — A sample that store a prescription for contacts.
- [`HKGlassesPrescription`](hkglassesprescription.md) — A sample that stores a prescription for glasses.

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

- [`HKGlassesPrescription`](hkglassesprescription.md) — A sample that stores a prescription for glasses.
- [`HKContactsPrescription`](hkcontactsprescription.md) — A sample that store a prescription for contacts.
- [`HKGlassesLensSpecification`](hkglasseslensspecification.md) — An object that contains the glasses prescription data for one eye.
- [`HKContactsLensSpecification`](hkcontactslensspecification.md) — An object that contains the contacts prescription data for one eye.
- [`HKLensSpecification`](hklensspecification.md) — An abstract superclass for lens specifications.
- [`HKVisionPrism`](hkvisionprism.md) — Prescription data for eye alignment.
- [`HKPrescriptionType`](hkprescriptiontype.md) — A type that identifies samples that store a prescription.
