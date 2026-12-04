---
title: "clinicalType"
path: /documentation/healthkit/hkclinicalrecord/clinicaltype
url: https://developer.apple.com/documentation/healthkit/hkclinicalrecord/clinicaltype
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# clinicalType

*Instance Property*

An identifier that indicates the type of record, such as an allergic reaction, a lab result, or a medical procedure.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
@NSCopying var clinicalType: HKClinicalType { get }
```

## See Also

### Accessing Clinical Record Data

- [`displayName`](displayname.md) — The primary display name as shown in the Health app.
- [`fhirResource`](fhirresource.md) — The Fast Healthcare Interoperability Resources (FHIR) data for this record.
