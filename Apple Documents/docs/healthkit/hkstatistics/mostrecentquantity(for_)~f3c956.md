---
title: "mostRecentQuantity(for:)"
path: /documentation/healthkit/hkstatistics/mostrecentquantity(for:)
url: https://developer.apple.com/documentation/healthkit/hkstatistics/mostrecentquantity(for:)
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# mostRecentQuantity(for:)

*Instance Method*

Returns the most recent value from all the samples that match the query and were created by the specified source.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
func mostRecentQuantity(for source: HKSource) -> HKQuantity?
```

## See Also

### Related Documentation

- [`discreteMostRecent`](../hkstatisticsoptions/discretemostrecent.md) — An option indicating that the system returns the most recent quantity from the matching samples. *(deprecated)*

### Getting the Most Recent Quantity

- [`mostRecentQuantity()`](mostrecentquantity().md) — Returns the most recent value from all the samples that match the query.
- [`mostRecentQuantityDateInterval()`](mostrecentquantitydateinterval().md) — Returns the date interval of the most recent sample that matches the query.
- [`mostRecentQuantityDateInterval(for:)`](mostrecentquantitydateinterval(for_)~88433d.md) — Returns the date interval of the most recent sample that matches the query and was created by the specified source.
