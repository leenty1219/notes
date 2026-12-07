---
title: "minimum"
path: /documentation/healthkit/hkworkoutzone/minimum
url: https://developer.apple.com/documentation/healthkit/hkworkoutzone/minimum
kind: property
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# minimum

*Instance Property*

The minimum threshold for the zone.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
var minimum: HKQuantity? { get }
```

## Discussion

If `nil`, the zone has no lower bound.

## See Also

### Accessing zone properties

- [`index`](index.md) — The zero-based index of the zone within the containing zone configuration, ordered from lowest to highest threshold.
- [`maximum`](maximum.md) — The maximum threshold for the zone.
