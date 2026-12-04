---
title: "sources"
path: /documentation/healthkit/hkstatistics/sources
url: https://developer.apple.com/documentation/healthkit/hkstatistics/sources
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# sources

*Instance Property*

An array containing all the sources contributing to these statistics.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var sources: [HKSource]? { get }
```

## Discussion

If the [`separateBySource`](../hkstatisticsoptions/separatebysource.md) option was specified, this property holds an array of all the sources included in the calculations. If the [`separateBySource`](../hkstatisticsoptions/separatebysource.md) option was not specified, the property contains `nil`.

## See Also

### Getting Property Data

- [`startDate`](startdate.md) — The start of the time period included in these statistics.
- [`endDate`](enddate.md) — The end of the time period included in these statistics.
- [`quantityType`](quantitytype.md) — The quantity type of the samples used to calculate these statistics.
