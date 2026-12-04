---
title: "averageQuantity()"
path: /documentation/healthkit/hkstatistics/averagequantity()
url: https://developer.apple.com/documentation/healthkit/hkstatistics/averagequantity()
kind: method
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# averageQuantity()

*Instance Method*

Returns the average value from all the samples that match the query.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
func averageQuantity() -> HKQuantity?
```

## Return Value

If the [`discreteAverage`](../hkstatisticsoptions/discreteaverage.md) option was set, this method returns a quantity object containing the average value of all samples matching the query; otherwise, it returns `nil`.

## See Also

### Related Documentation

- [`endDate`](enddate.md) — The end of the time period included in these statistics.
- [`startDate`](startdate.md) — The start of the time period included in these statistics.

### Getting Statistics Data

- [`averageQuantity(for:)`](averagequantity(for_)~8785fa.md) — Returns the average value from all the samples that match the query and that were created by the specified source.
- [`maximumQuantity()`](maximumquantity().md) — Returns the maximum value from all the samples that match the query.
- [`maximumQuantity(for:)`](maximumquantity(for_)~5ad7c2.md) — Returns the maximum value from all the samples that match the query and that were created by the specified source.
- [`minimumQuantity()`](minimumquantity().md) — Returns the minimum value from all the samples that match the query.
- [`minimumQuantity(for:)`](minimumquantity(for_)~28b332.md) — Returns the minimum value from all the samples that match the query and that were created by the specified source.
- [`sumQuantity()`](sumquantity().md) — Returns the sum of all the samples that match the query.
- [`sumQuantity(for:)`](sumquantity(for_)~d4de51.md) — Returns the sum of all the samples that match the query and that were created by the specified source.
- [`duration()`](duration().md) — Returns the total duration covering all the samples that match the query.
- [`duration(for:)`](duration(for_)~cc05fc.md) — Returns the total duration covering all the samples created by the specified source that also match the query.
