---
title: "hasUndeterminedDuration"
path: /documentation/healthkit/hksample/hasundeterminedduration
url: https://developer.apple.com/documentation/healthkit/hksample/hasundeterminedduration
kind: property
module: HealthKit
platforms: "iOS 14.3+, iPadOS 14.3+, Mac Catalyst 14.3+, macOS 13.0+, visionOS 1.0+, watchOS 7.2+"
---

# hasUndeterminedDuration

*Instance Property*

Indicates whether the sample has an unknown duration.

**Availability:** iOS 14.3+, iPadOS 14.3+, Mac Catalyst 14.3+, macOS 13.0+, visionOS 1.0+, watchOS 7.2+

```swift
var hasUndeterminedDuration: Bool { get }
```

## Discussion

This property is [`true`](../../swift/true.md) if the sample’s [`endDate`](enddate.md) property is [`distantFuture`](../../foundation/nsdate/distantfuture.md).

## See Also

### Accessing the Sample’s Data

- [`startDate`](startdate.md) — The sample’s start date.
- [`endDate`](enddate.md) — The sample’s end date.
- [`sampleType`](sampletype.md) — The sample type.
