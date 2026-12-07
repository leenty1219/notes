---
title: "isEqual(to:)"
path: /documentation/foundation/nsdate/isequal(to:)
url: https://developer.apple.com/documentation/foundation/nsdate/isequal(to:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isEqual(to:)

*Instance Method*

Returns a Boolean value that indicates whether a given object is a date that is exactly equal the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isEqual(to otherDate: Date) -> Bool
```

## Parameters

- `otherDate`: The date to compare with the receiver.

## Return Value

[`true`](../../swift/true.md) if the `otherDate` is an [`NSDate`](../nsdate.md) object and is exactly equal to the receiver, otherwise [`false`](../../swift/false.md).

## Discussion

This method detects sub-second differences between dates. If you want to compare dates with a less fine granularity, use [`timeIntervalSince(_:)`](timeintervalsince(__)~1125cb.md) to compare the two dates.

## See Also

### Related Documentation

- [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) — Returns a Boolean value that indicates whether the receiver and a given object are equal.

### Comparing Dates

- [`earlierDate(_:)`](earlierdate(__)~194597.md) — Returns the earlier of the receiver and another given date.
- [`laterDate(_:)`](laterdate(__)~845193.md) — Returns the later of the receiver and another given date.
- [`compare(_:)`](compare(__)~fdc881.md) — Indicates the temporal ordering of the receiver and another given date.
