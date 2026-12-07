---
title: "HKClinicalTypeIdentifier"
path: /documentation/healthkit/hkclinicaltypeidentifier
url: https://developer.apple.com/documentation/healthkit/hkclinicaltypeidentifier
kind: struct
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# HKClinicalTypeIdentifier

*Structure*

A type identifier for the different categories of clinical records.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
struct HKClinicalTypeIdentifier
```

## Mentioned in

- [Accessing Health Records](accessing-health-records.md)
- [Authorizing access to health data](authorizing-access-to-health-data.md)

## Overview

Clinical record samples are read-only, so you can’t request authorization to share clinical record types. You can’t create or save new [`HKClinicalRecord`](hkclinicalrecord.md) objects.

For additional information, see [Accessing Health Records](accessing-health-records.md).

## Topics

### Clinical Record Type Identifiers

- [`allergyRecord`](hkclinicaltypeidentifier/allergyrecord.md) — A type identifier for records of allergic or intolerant reactions.
- [`clinicalNoteRecord`](hkclinicaltypeidentifier/clinicalnoterecord.md) — A type identifier for records of clinical notes.
- [`conditionRecord`](hkclinicaltypeidentifier/conditionrecord.md) — A type identifier for records of a condition, problem, diagnosis, or other event.
- [`immunizationRecord`](hkclinicaltypeidentifier/immunizationrecord.md) — A type identifier for records of the current or historical administration of vaccines.
- [`labResultRecord`](hkclinicaltypeidentifier/labresultrecord.md) — A type identifier for records of lab results.
- [`medicationRecord`](hkclinicaltypeidentifier/medicationrecord.md) — A type identifier for records of medication.
- [`procedureRecord`](hkclinicaltypeidentifier/procedurerecord.md) — A type identifier for records of procedures.
- [`vitalSignRecord`](hkclinicaltypeidentifier/vitalsignrecord.md) — A type identifier for records of vital signs.
- [`coverageRecord`](hkclinicaltypeidentifier/coveragerecord.md) — A type identifier for records containing information about the user’s insurance coverage.

### Initializers

- [`init(rawValue:)`](hkclinicaltypeidentifier/init(rawvalue_)~856649.md) — Returns a new clinical record type identifier for the provided string.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
