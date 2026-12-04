---
title: "compare(_:)"
path: /documentation/foundation/nsdate/compare(_:)
url: https://developer.apple.com/documentation/foundation/nsdate/compare(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# compare(_:)

*Instance Method*

Indicates the temporal ordering of the receiver and another given date.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func compare(_ other: Date) -> ComparisonResult
```

## Parameters

- `other`: The date with which to compare the receiver.

  This value must not be `nil`. If the value is `nil`, the behavior is undefined and may change in future versions of macOS.

## Return Value

If:

- The receiver and `anotherDate` are exactly equal to each other, [`ComparisonResult.orderedSame`](../comparisonresult/orderedsame.md)
- The receiver is later in time than `anotherDate`, [`ComparisonResult.orderedDescending`](../comparisonresult/ordereddescending.md)
- The receiver is earlier in time than `anotherDate`, [`ComparisonResult.orderedAscending`](../comparisonresult/orderedascending.md).

## Discussion

This method detects sub-second differences between dates. If you want to compare dates with a less fine granularity, use [`timeIntervalSince(_:)`](timeintervalsince(__)~1125cb.md) to compare the two dates.

## See Also

### Related Documentation

- [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) — Returns a Boolean value that indicates whether the receiver and a given object are equal.

### Comparing Dates

- [`isEqual(to:)`](isequal(to_)~36f94a.md) — Returns a Boolean value that indicates whether a given object is a date that is exactly equal the receiver.
- [`earlierDate(_:)`](earlierdate(__)~194597.md) — Returns the earlier of the receiver and another given date.
- [`laterDate(_:)`](laterdate(__)~845193.md) — Returns the later of the receiver and another given date.
