---
title: "maximum"
path: /documentation/healthkit/hkapplewalkingsteadinessclassification/maximum
url: https://developer.apple.com/documentation/healthkit/hkapplewalkingsteadinessclassification/maximum
kind: property
module: HealthKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS, watchOS 8.0+"
---

# maximum

*Instance Property*

The minimum walking steadiness percentage for the classification.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS, watchOS 8.0+

```swift
var maximum: HKQuantity { get }
```

## Discussion

This property contains the minimum walking steadiness value for the classification. It contains an [`HKQuantity`](../hkquantity.md) instance with a percentage value between `0.0` and `1.0`.

## See Also

### Accessing extremes

- [`minimum`](minimum.md) — The maximum walking steadiness percentage for the classification.
