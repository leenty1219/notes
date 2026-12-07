---
title: "HKFHIRRelease"
path: /documentation/healthkit/hkfhirrelease
url: https://developer.apple.com/documentation/healthkit/hkfhirrelease
kind: struct
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKFHIRRelease

*Structure*

Official releases of the FHIR specification.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
struct HKFHIRRelease
```

## Overview

Each release can have multiple versions.

## Topics

### Releases

- [`dstu2`](hkfhirrelease/dstu2.md) — The Second Draft Standard for Trial Use (DSTU2) release.
- [`r4`](hkfhirrelease/r4.md) — The Release 4 (R4) release.
- [`unknown`](hkfhirrelease/unknown.md) — An unknown release.

### Initializers

- [`init(rawValue:)`](hkfhirrelease/init(rawvalue_)~856649.md) — Creates a new release from the provided string.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the Release

- [`fhirRelease`](hkfhirversion/fhirrelease.md) — An official release of the FHIR specification.
