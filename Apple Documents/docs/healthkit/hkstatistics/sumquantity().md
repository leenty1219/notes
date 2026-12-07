---
title: "sumQuantity()"
path: /documentation/healthkit/hkstatistics/sumquantity()
url: https://developer.apple.com/documentation/healthkit/hkstatistics/sumquantity()
kind: method
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# sumQuantity()

*Instance Method*

Returns the sum of all the samples that match the query.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
func sumQuantity() -> HKQuantity?
```

## Return Value

If the [`cumulativeSum`](../hkstatisticsoptions/cumulativesum.md) option was set, this method returns a quantity object containing the sum of all the samples matching the query; otherwise, it returns `nil`.

## Mentioned in

- [Executing Statistics Collection Queries](../executing-statistics-collection-queries.md)

## See Also

### Related Documentation

- [`endDate`](enddate.md) — The end of the time period included in these statistics.
- [`startDate`](startdate.md) — The start of the time period included in these statistics.

### Getting Statistics Data

- [`averageQuantity()`](averagequantity().md) — Returns the average value from all the samples that match the query.
- [`averageQuantity(for:)`](averagequantity(for_)~8785fa.md) — Returns the average value from all the samples that match the query and that were created by the specified source.
- [`maximumQuantity()`](maximumquantity().md) — Returns the maximum value from all the samples that match the query.
- [`maximumQuantity(for:)`](maximumquantity(for_)~5ad7c2.md) — Returns the maximum value from all the samples that match the query and that were created by the specified source.
- [`minimumQuantity()`](minimumquantity().md) — Returns the minimum value from all the samples that match the query.
- [`minimumQuantity(for:)`](minimumquantity(for_)~28b332.md) — Returns the minimum value from all the samples that match the query and that were created by the specified source.
- [`sumQuantity(for:)`](sumquantity(for_)~d4de51.md) — Returns the sum of all the samples that match the query and that were created by the specified source.
- [`duration()`](duration().md) — Returns the total duration covering all the samples that match the query.
- [`duration(for:)`](duration(for_)~cc05fc.md) — Returns the total duration covering all the samples created by the specified source that also match the query.
