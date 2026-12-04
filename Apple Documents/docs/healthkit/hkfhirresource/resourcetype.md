---
title: "resourceType"
path: /documentation/healthkit/hkfhirresource/resourcetype
url: https://developer.apple.com/documentation/healthkit/hkfhirresource/resourcetype
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# resourceType

*Instance Property*

The value from the FHIR resource’s `resourceType` field.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
var resourceType: HKFHIRResourceType { get }
```

## Mentioned in

- [Accessing Health Records](../accessing-health-records.md)

## See Also

### Accessing FHIR Data

- [`identifier`](identifier.md) — The value from the FHIR resource’s `id` field.
- [`fhirVersion`](fhirversion.md) — The FHIR version used by this resource.
- [`HKFHIRVersion`](../hkfhirversion.md) — The FHIR version.
- [`HKFHIRResourceType`](../hkfhirresourcetype.md) — The FHIR resource types supported in HealthKit.
- [`sourceURL`](sourceurl.md) — The full URL for the source of the FHIR resource.
- [`data`](data.md) — The JSON representation of the FHIR resource.
