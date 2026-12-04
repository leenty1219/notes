---
title: "sample"
path: /documentation/healthkit/hkquantityseriessamplequerydescriptor/result/sample
url: https://developer.apple.com/documentation/healthkit/hkquantityseriessamplequerydescriptor/result/sample
kind: property
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# sample

*Instance Property*

The quantity sample that owns the series of data entries.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
let sample: HKQuantitySample?
```

## Discussion

HealthKit sets this value to `nil` unless you included the [`includeSample`](../options-swift.struct/includesample.md) option when you created the series query descriptor.

## See Also

### Accessing Sample Data

- [`quantity`](quantity.md) — The quantity stored by the data entry.
- [`dateInterval`](dateinterval.md) — The date interval for the entry.
