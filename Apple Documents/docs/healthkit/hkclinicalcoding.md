---
title: "HKClinicalCoding"
path: /documentation/healthkit/hkclinicalcoding
url: https://developer.apple.com/documentation/healthkit/hkclinicalcoding
kind: class
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# HKClinicalCoding

*Class*

A clinical coding that represents a medical concept using a standardized coding system.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class HKClinicalCoding
```

## Overview

A clinical coding pairs a [`system`](hkclinicalcoding/system.md), an optional [`version`](hkclinicalcoding/version.md), and a [`code`](hkclinicalcoding/code.md) which identify a medical concept.

This model is closely related to the [FHIR Coding model](https://build.fhir.org/datatypes.html#Coding).

## Topics

### Initializers

- [`init(coder:)`](hkclinicalcoding/init(coder_)~4dd5ba.md)
- [`init(system:version:code:)`](hkclinicalcoding/init(system_version_code_)~7f0fa1.md) — Creates a clinical coding with the specified system, version, and code.

### Instance Properties

- [`code`](hkclinicalcoding/code.md) — The clinical code that represents a medical concept inside the coding system.
- [`system`](hkclinicalcoding/system.md) — The string that identifies the coding system that defines this clinical code.
- [`version`](hkclinicalcoding/version.md) — The version of the coding system.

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

- [`HKHealthConceptIdentifier`](hkhealthconceptidentifier.md) — A unique identifier for a specific health concept within a domain.
- [`HKMedicationConcept`](hkmedicationconcept.md) — An object that describes a specific medication concept.
- [`HKMedicationDoseEvent`](hkmedicationdoseevent.md)
- [`HKMedicationDoseEventType`](hkmedicationdoseeventtype.md)
- [`HKUserAnnotatedMedication`](hkuserannotatedmedication.md) — A reference to the tracked medication and the details a person can customize.
- [`HKUserAnnotatedMedicationQuery`](hkuserannotatedmedicationquery.md)
- [`HKUserAnnotatedMedicationType`](hkuserannotatedmedicationtype.md)
- [`HKHealthConceptDomain`](hkhealthconceptdomain.md) — A domain that represents a health concept.
- [`HKMedicationGeneralForm`](hkmedicationgeneralform.md) — The manufactured form of a medication.
- [`HKUserAnnotatedMedicationQueryDescriptor`](hkuserannotatedmedicationquerydescriptor.md)
