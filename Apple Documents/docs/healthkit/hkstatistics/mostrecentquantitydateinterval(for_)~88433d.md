---
title: "mostRecentQuantityDateInterval(for:)"
path: /documentation/healthkit/hkstatistics/mostrecentquantitydateinterval(for:)
url: https://developer.apple.com/documentation/healthkit/hkstatistics/mostrecentquantitydateinterval(for:)
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# mostRecentQuantityDateInterval(for:)

*Instance Method*

Returns the date interval of the most recent sample that matches the query and was created by the specified source.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
func mostRecentQuantityDateInterval(for source: HKSource) -> DateInterval?
```

## See Also

### Related Documentation

- [`discreteMostRecent`](../hkstatisticsoptions/discretemostrecent.md) — An option indicating that the system returns the most recent quantity from the matching samples. *(deprecated)*

### Getting the Most Recent Quantity

- [`mostRecentQuantity()`](mostrecentquantity().md) — Returns the most recent value from all the samples that match the query.
- [`mostRecentQuantity(for:)`](mostrecentquantity(for_)~f3c956.md) — Returns the most recent value from all the samples that match the query and were created by the specified source.
- [`mostRecentQuantityDateInterval()`](mostrecentquantitydateinterval().md) — Returns the date interval of the most recent sample that matches the query.
