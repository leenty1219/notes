---
title: "HKMedicationConcept"
path: /documentation/healthkit/hkmedicationconcept
url: https://developer.apple.com/documentation/healthkit/hkmedicationconcept
kind: class
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# HKMedicationConcept

*Class*

An object that describes a specific medication concept.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class HKMedicationConcept
```

## Overview

A medication concept represents the idea of a medication, like ibuprofen or insulin. It can have clinical significance, or can be created by the person using your app.

## Topics

### Initializers

- [`init(coder:)`](hkmedicationconcept/init(coder_)~4dd5ba.md)

### Instance Properties

- [`displayText`](hkmedicationconcept/displaytext.md) — The display name for this medication.
- [`generalForm`](hkmedicationconcept/generalform.md) — The general form the medication is manufactured in.
- [`identifier`](hkmedicationconcept/identifier.md) — The unique identifier for the specific medication concept.
- [`relatedCodings`](hkmedicationconcept/relatedcodings.md) — The set of related clinical codings for the medication.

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

### Medication queries

- [`HKClinicalCoding`](hkclinicalcoding.md) — A clinical coding that represents a medical concept using a standardized coding system.
- [`HKHealthConceptIdentifier`](hkhealthconceptidentifier.md) — A unique identifier for a specific health concept within a domain.
- [`HKMedicationDoseEvent`](hkmedicationdoseevent.md)
- [`HKMedicationDoseEventType`](hkmedicationdoseeventtype.md)
- [`HKUserAnnotatedMedication`](hkuserannotatedmedication.md) — A reference to the tracked medication and the details a person can customize.
- [`HKUserAnnotatedMedicationQuery`](hkuserannotatedmedicationquery.md)
- [`HKUserAnnotatedMedicationType`](hkuserannotatedmedicationtype.md)
- [`HKHealthConceptDomain`](hkhealthconceptdomain.md) — A domain that represents a health concept.
- [`HKMedicationGeneralForm`](hkmedicationgeneralform.md) — The manufactured form of a medication.
- [`HKUserAnnotatedMedicationQueryDescriptor`](hkuserannotatedmedicationquerydescriptor.md)
