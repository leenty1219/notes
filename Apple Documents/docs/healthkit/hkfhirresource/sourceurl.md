---
title: "sourceURL"
path: /documentation/healthkit/hkfhirresource/sourceurl
url: https://developer.apple.com/documentation/healthkit/hkfhirresource/sourceurl
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# sourceURL

*Instance Property*

The full URL for the source of the FHIR resource.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
var sourceURL: URL? { get }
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
- [`data`](data.md) — The JSON representation of the FHIR resource.
