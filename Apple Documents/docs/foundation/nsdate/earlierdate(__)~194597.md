---
title: "earlierDate(_:)"
path: /documentation/foundation/nsdate/earlierdate(_:)
url: https://developer.apple.com/documentation/foundation/nsdate/earlierdate(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# earlierDate(_:)

*Instance Method*

Returns the earlier of the receiver and another given date.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func earlierDate(_ anotherDate: Date) -> Date
```

## Parameters

- `anotherDate`: The date with which to compare the receiver.

## Return Value

The earlier of the receiver and `anotherDate`, determined using [`timeIntervalSince(_:)`](timeintervalsince(__)~1125cb.md). If the receiver and `anotherDate` represent the same date, returns the receiver.

## See Also

### Related Documentation

- [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) — Returns a Boolean value that indicates whether the receiver and a given object are equal.

### Comparing Dates

- [`isEqual(to:)`](isequal(to_)~36f94a.md) — Returns a Boolean value that indicates whether a given object is a date that is exactly equal the receiver.
- [`laterDate(_:)`](laterdate(__)~845193.md) — Returns the later of the receiver and another given date.
- [`compare(_:)`](compare(__)~fdc881.md) — Indicates the temporal ordering of the receiver and another given date.
