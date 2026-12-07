---
title: "quantityType"
path: /documentation/healthkit/hkstatistics/quantitytype
url: https://developer.apple.com/documentation/healthkit/hkstatistics/quantitytype
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# quantityType

*Instance Property*

The quantity type of the samples used to calculate these statistics.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var quantityType: HKQuantityType { get }
```

## Discussion

The quantity type from the statistics query used to generate these statistics.

## See Also

### Getting Property Data

- [`startDate`](startdate.md) — The start of the time period included in these statistics.
- [`endDate`](enddate.md) — The end of the time period included in these statistics.
- [`sources`](sources.md) — An array containing all the sources contributing to these statistics.
