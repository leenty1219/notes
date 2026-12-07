---
title: "fhirVersion"
path: /documentation/healthkit/hkfhirresource/fhirversion
url: https://developer.apple.com/documentation/healthkit/hkfhirresource/fhirversion
kind: property
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+"
---

# fhirVersion

*Instance Property*

The FHIR version used by this resource.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+

```swift
@NSCopying var fhirVersion: HKFHIRVersion { get }
```

## See Also

### Accessing FHIR Data

- [`identifier`](identifier.md) — The value from the FHIR resource’s `id` field.
- [`HKFHIRVersion`](../hkfhirversion.md) — The FHIR version.
- [`resourceType`](resourcetype.md) — The value from the FHIR resource’s `resourceType` field.
- [`HKFHIRResourceType`](../hkfhirresourcetype.md) — The FHIR resource types supported in HealthKit.
- [`sourceURL`](sourceurl.md) — The full URL for the source of the FHIR resource.
- [`data`](data.md) — The JSON representation of the FHIR resource.
