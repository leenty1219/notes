---
title: "HKVerifiableClinicalRecordCredentialType"
path: /documentation/healthkit/hkverifiableclinicalrecordcredentialtype
url: https://developer.apple.com/documentation/healthkit/hkverifiableclinicalrecordcredentialtype
kind: struct
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS 1.0+, watchOS 8.5+"
---

# HKVerifiableClinicalRecordCredentialType

*Structure*

The type of record returned by a verifiable clinical record query.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS 1.0+, watchOS 8.5+

```swift
struct HKVerifiableClinicalRecordCredentialType
```

## Topics

### Identifying Record Types

- [`covid19`](hkverifiableclinicalrecordcredentialtype/covid19.md) — A value that represents records about COVID-19.
- [`immunization`](hkverifiableclinicalrecordcredentialtype/immunization.md) — A value that represents immunizations.
- [`laboratory`](hkverifiableclinicalrecordcredentialtype/laboratory.md) — A value that represents laboratory results.
- [`recovery`](hkverifiableclinicalrecordcredentialtype/recovery.md) — A value that represents recovery information.

### Creating Record Types

- [`init(rawValue:)`](hkverifiableclinicalrecordcredentialtype/init(rawvalue_)~856649.md) — Creates a record type based on the provided string.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Clinical record queries

- [`HKVerifiableClinicalRecordQueryDescriptor`](hkverifiableclinicalrecordquerydescriptor.md) — A query interface that provides one-time access to a SMART Health Card or EU Digital COVID Certificate using Swift concurrency.
- [`HKVerifiableClinicalRecordQuery`](hkverifiableclinicalrecordquery.md) — A query for one-time access to a SMART Health Card or EU Digital COVID Certificate.
- [`HKVerifiableClinicalRecordSourceType`](hkverifiableclinicalrecordsourcetype.md) — The source type for the verifiable clinical record.
- [`HKDocumentQuery`](hkdocumentquery.md) — A query that returns a snapshot of all matching documents currently saved in the HealthKit store.
