---
title: "HKVerifiableClinicalRecordSourceType"
path: /documentation/healthkit/hkverifiableclinicalrecordsourcetype
url: https://developer.apple.com/documentation/healthkit/hkverifiableclinicalrecordsourcetype
kind: struct
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS 1.0+, watchOS 8.5+"
---

# HKVerifiableClinicalRecordSourceType

*Structure*

The source type for the verifiable clinical record.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS 1.0+, watchOS 8.5+

```swift
struct HKVerifiableClinicalRecordSourceType
```

## Topics

### Identifying Source Types

- [`euDigitalCOVIDCertificate`](hkverifiableclinicalrecordsourcetype/eudigitalcovidcertificate.md) — A value indicating EU Digital COVID Certificates.
- [`smartHealthCard`](hkverifiableclinicalrecordsourcetype/smarthealthcard.md) — A value indicating SMART health cards.

### Creating Source Types

- [`init(rawValue:)`](hkverifiableclinicalrecordsourcetype/init(rawvalue_)~856649.md) — Creates a source type based on the provided string.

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
- [`HKVerifiableClinicalRecordCredentialType`](hkverifiableclinicalrecordcredentialtype.md) — The type of record returned by a verifiable clinical record query.
- [`HKDocumentQuery`](hkdocumentquery.md) — A query that returns a snapshot of all matching documents currently saved in the HealthKit store.
