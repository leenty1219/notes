---
title: "quantityType"
path: /documentation/healthkit/hkquantitysample/quantitytype
url: https://developer.apple.com/documentation/healthkit/hkquantitysample/quantitytype
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# quantityType

*Instance Property*

The quantity type for this sample.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
@NSCopying var quantityType: HKQuantityType { get }
```

## Discussion

This property contains a reference to the [`sampleType`](../hksample/sampletype.md) property that is cast as an [`HKQuantityType`](../hkquantitytype.md) object.

## See Also

### Getting Property Data

- [`quantity`](quantity.md) — The quantity for this sample.
- [`count`](count.md) — The number of quantities contained in this sample.
