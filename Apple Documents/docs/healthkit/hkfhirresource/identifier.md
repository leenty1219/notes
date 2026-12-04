---
title: "identifier"
path: /documentation/healthkit/hkfhirresource/identifier
url: https://developer.apple.com/documentation/healthkit/hkfhirresource/identifier
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# identifier

*Instance Property*

The value from the FHIR resource’s `id` field.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
var identifier: String { get }
```

## Mentioned in

- [Accessing Health Records](../accessing-health-records.md)

## Discussion

This identifier is only unique for a particular resource type from a given source. To uniquely identify a FHIR resource, you must compare the [`identifier`](identifier.md) and [`resourceType`](resourcetype.md) properties from the [`HKFHIRResource`](../hkfhirresource.md) object and the [`bundleIdentifier`](../hksource/bundleidentifier.md) property from the clinical record’s [`source`](../hkobject/source.md).

## See Also

### Accessing FHIR Data

- [`fhirVersion`](fhirversion.md) — The FHIR version used by this resource.
- [`HKFHIRVersion`](../hkfhirversion.md) — The FHIR version.
- [`resourceType`](resourcetype.md) — The value from the FHIR resource’s `resourceType` field.
- [`HKFHIRResourceType`](../hkfhirresourcetype.md) — The FHIR resource types supported in HealthKit.
- [`sourceURL`](sourceurl.md) — The full URL for the source of the FHIR resource.
- [`data`](data.md) — The JSON representation of the FHIR resource.
