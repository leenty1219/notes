---
title: "duration()"
path: /documentation/healthkit/hkstatistics/duration()
url: https://developer.apple.com/documentation/healthkit/hkstatistics/duration()
kind: method
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# duration()

*Instance Method*

Returns the total duration covering all the samples that match the query.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func duration() -> HKQuantity?
```

## Discussion

If you set the [`duration`](../hkstatisticsoptions/duration.md) option, this method returns a quantity object containing total duration covering all the samples that match the query; otherwise, it returns `nil`.

## See Also

### Getting Statistics Data

- [`averageQuantity()`](averagequantity().md) — Returns the average value from all the samples that match the query.
- [`averageQuantity(for:)`](averagequantity(for_)~8785fa.md) — Returns the average value from all the samples that match the query and that were created by the specified source.
- [`maximumQuantity()`](maximumquantity().md) — Returns the maximum value from all the samples that match the query.
- [`maximumQuantity(for:)`](maximumquantity(for_)~5ad7c2.md) — Returns the maximum value from all the samples that match the query and that were created by the specified source.
- [`minimumQuantity()`](minimumquantity().md) — Returns the minimum value from all the samples that match the query.
- [`minimumQuantity(for:)`](minimumquantity(for_)~28b332.md) — Returns the minimum value from all the samples that match the query and that were created by the specified source.
- [`sumQuantity()`](sumquantity().md) — Returns the sum of all the samples that match the query.
- [`sumQuantity(for:)`](sumquantity(for_)~d4de51.md) — Returns the sum of all the samples that match the query and that were created by the specified source.
- [`duration(for:)`](duration(for_)~cc05fc.md) — Returns the total duration covering all the samples created by the specified source that also match the query.
