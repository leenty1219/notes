---
title: "mostRecentQuantity"
path: /documentation/healthkit/hkdiscretequantitysample/mostrecentquantity
url: https://developer.apple.com/documentation/healthkit/hkdiscretequantitysample/mostrecentquantity
kind: property
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# mostRecentQuantity

*Instance Property*

The most recent quantity contained by the sample.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@NSCopying var mostRecentQuantity: HKQuantity { get }
```

## Discussion

The sample sorts its contained quantities based on the [`startDate`](../../foundation/nsdateinterval/startdate.md) property for the quantity’s date interval.

## See Also

### Accessing Calculated Values

- [`averageQuantity`](averagequantity.md) — The average of all quantities contained by the sample.
- [`maximumQuantity`](maximumquantity.md) — The maximum quantity contained by the sample.
- [`minimumQuantity`](minimumquantity.md) — The minimum value contained by the sample.
- [`mostRecentQuantityDateInterval`](mostrecentquantitydateinterval.md) — The date interval for the most recent quantity contained by the sample.
