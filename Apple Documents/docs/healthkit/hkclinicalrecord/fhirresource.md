---
title: "fhirResource"
path: /documentation/healthkit/hkclinicalrecord/fhirresource
url: https://developer.apple.com/documentation/healthkit/hkclinicalrecord/fhirresource
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# fhirResource

*Instance Property*

The Fast Healthcare Interoperability Resources (FHIR) data for this record.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
@NSCopying var fhirResource: HKFHIRResource? { get }
```

## Mentioned in

- [Accessing Health Records](../accessing-health-records.md)

## See Also

### Accessing Clinical Record Data

- [`clinicalType`](clinicaltype.md) — An identifier that indicates the type of record, such as an allergic reaction, a lab result, or a medical procedure.
- [`displayName`](displayname.md) — The primary display name as shown in the Health app.
