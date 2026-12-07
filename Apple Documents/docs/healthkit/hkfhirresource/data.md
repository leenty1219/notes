---
title: "data"
path: /documentation/healthkit/hkfhirresource/data
url: https://developer.apple.com/documentation/healthkit/hkfhirresource/data
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# data

*Instance Property*

The JSON representation of the FHIR resource.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
var data: Data { get }
```

## Mentioned in

- [Accessing Health Records](../accessing-health-records.md)

## See Also

### Accessing FHIR Data

- [`identifier`](identifier.md) — The value from the FHIR resource’s `id` field.
- [`fhirVersion`](fhirversion.md) — The FHIR version used by this resource.
- [`HKFHIRVersion`](../hkfhirversion.md) — The FHIR version.
- [`resourceType`](resourcetype.md) — The value from the FHIR resource’s `resourceType` field.
- [`HKFHIRResourceType`](../hkfhirresourcetype.md) — The FHIR resource types supported in HealthKit.
- [`sourceURL`](sourceurl.md) — The full URL for the source of the FHIR resource.
