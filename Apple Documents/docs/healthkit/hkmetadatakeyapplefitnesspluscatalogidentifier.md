---
title: "HKMetadataKeyAppleFitnessPlusCatalogIdentifier"
path: /documentation/healthkit/hkmetadatakeyapplefitnesspluscatalogidentifier
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeyapplefitnesspluscatalogidentifier
kind: var
module: HealthKit
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, visionOS 2.2+, watchOS 11.2+"
---

# HKMetadataKeyAppleFitnessPlusCatalogIdentifier

*Global Variable*

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, visionOS 2.2+, watchOS 11.2+

```swift
let HKMetadataKeyAppleFitnessPlusCatalogIdentifier: String
```

## Discussion

Contains the catalog identifier of the Fitness+ workout.

This key only exists if the workout was completed in Fitness+. The expected value type is an NSString containing the Fitness+ catalog identifier.

## See Also

### Constants

- [`HKDataTypeIdentifierStateOfMind`](hkdatatypeidentifierstateofmind.md)
- [`HKMetadataKeyMaximumLightIntensity`](hkmetadatakeymaximumlightintensity.md) — A key that indicates the maximum intensity of light for an outdoor time sample.
- [`HKPredicateKeyPathWorkoutEffortRelationship`](hkpredicatekeypathworkouteffortrelationship.md)
