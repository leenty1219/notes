---
title: "intersection(with:)"
path: /documentation/foundation/nsdateinterval/intersection(with:)
url: https://developer.apple.com/documentation/foundation/nsdateinterval/intersection(with:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# intersection(with:)

*Instance Method*

Returns the intersection between the receiver and the specified date interval.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func intersection(with dateInterval: DateInterval) -> DateInterval?
```

## Parameters

- `dateInterval`: The date interval with which to calculate the intersection of the receiver.

## Return Value

A date interval for the intersection of the receiver and `dateInterval`, or `nil` if no intersection occurs.

## Discussion

Calculating the intersection of date intervals is a commutative and associative operation. The intersection of a date interval with itself is equal to itself.

The following figure illustrates five `NSDateInterval` objects plotted on an arbitrary time axis. Each date interval spans its [`duration`](duration.md) from left to right, from its [`startDate`](startdate.md) to its [`endDate`](enddate.md).

![](https://developer.apple.com/images/com.apple.foundation/media-2556958@2x.png)

The date intervals labeled **A** and **B** do not intersect, because the [`startDate`](startdate.md) of **B** occurs later than the [`endDate`](enddate.md) of **A**.

The date intervals  labeled **C** and **D** do intersect. The date interval labeled **E** represents the result of calculating the intersection between **C** and **D**.

## See Also

### Determining Intersections

- [`intersects(_:)`](intersects(__)~05159f.md) — Indicates whether the receiver intersects with the specified date interval.
