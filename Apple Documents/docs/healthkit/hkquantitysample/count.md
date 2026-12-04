---
title: "count"
path: /documentation/healthkit/hkquantitysample/count
url: https://developer.apple.com/documentation/healthkit/hkquantitysample/count
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# count

*Instance Property*

The number of quantities contained in this sample.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
var count: Int { get }
```

## Mentioned in

- [Accessing condensed workout samples](../accessing-condensed-workout-samples.md)

## Discussion

Samples created using one of the `init()` methods have a [`count`](count.md) of `1`. Samples created using an [`HKQuantitySeriesSampleBuilder`](../hkquantityseriessamplebuilder.md) may have a [`count`](count.md) greater than `1`.

## See Also

### Related Documentation

- [`HKQuantitySeriesSampleQuery`](../hkquantityseriessamplequery.md) — A query that accesses the series data associated with a quantity sample.

### Getting Property Data

- [`quantity`](quantity.md) — The quantity for this sample.
- [`quantityType`](quantitytype.md) — The quantity type for this sample.
