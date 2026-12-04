---
title: "HKMetadataKeyMaximumLightIntensity"
path: /documentation/healthkit/hkmetadatakeymaximumlightintensity
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeymaximumlightintensity
kind: var
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+, watchOS 10.0+"
---

# HKMetadataKeyMaximumLightIntensity

*Global Variable*

A key that indicates the maximum intensity of light for an outdoor time sample.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+, watchOS 10.0+

```swift
let HKMetadataKeyMaximumLightIntensity: String
```

## Discussion

The expected value type is an [`HKQuantity`](hkquantity.md) expressed in [`lux()`](hkunit/lux().md).

## See Also

### Constants

- [`HKDataTypeIdentifierStateOfMind`](hkdatatypeidentifierstateofmind.md)
- [`HKMetadataKeyAppleFitnessPlusCatalogIdentifier`](hkmetadatakeyapplefitnesspluscatalogidentifier.md)
- [`HKPredicateKeyPathWorkoutEffortRelationship`](hkpredicatekeypathworkouteffortrelationship.md)
