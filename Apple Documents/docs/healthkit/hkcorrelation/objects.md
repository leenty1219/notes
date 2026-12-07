---
title: "objects"
path: /documentation/healthkit/hkcorrelation/objects
url: https://developer.apple.com/documentation/healthkit/hkcorrelation/objects
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# objects

*Instance Property*

The set of sample objects that make up the correlation.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var objects: Set<HKSample> { get }
```

## Discussion

This property contains the quantity and category samples that are grouped into this correlation. Blood pressure correlations always include two quantity samples that represent the systolic and diastolic values. In contrast, food correlations can contain a wide range of dietary information about the food, including information about the fat, protein, carbohydrates, energy, and vitamins consumed.

## See Also

### Getting Correlation Data

- [`correlationType`](correlationtype.md) — The type for this correlation.
- [`objects(for:)`](objects(for_)~eca8dc.md) — Returns a set containing all the objects of the specified type in the correlation.
