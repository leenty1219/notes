---
title: "maximum"
path: /documentation/healthkit/hkworkoutzone/maximum
url: https://developer.apple.com/documentation/healthkit/hkworkoutzone/maximum
kind: property
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# maximum

*Instance Property*

The maximum threshold for the zone.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
var maximum: HKQuantity? { get }
```

## Discussion

If `nil`, the zone has no upper bound.

## See Also

### Accessing zone properties

- [`index`](index.md) — The zero-based index of the zone within the containing zone configuration, ordered from lowest to highest threshold.
- [`minimum`](minimum.md) — The minimum threshold for the zone.
