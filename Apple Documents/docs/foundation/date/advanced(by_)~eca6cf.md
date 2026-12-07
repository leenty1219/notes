---
title: "advanced(by:)"
path: /documentation/foundation/date/advanced(by:)
url: https://developer.apple.com/documentation/foundation/date/advanced(by:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# advanced(by:)

*Instance Method*

Returns a date offset the specified time interval from this date.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func advanced(by n: TimeInterval) -> Date
```

## Parameters

- `n`: The time interval offset.

## Return Value

A date offset the specified time interval from this date.

## See Also

### Adding or Subtracting a Time Interval

- [`addTimeInterval(_:)`](addtimeinterval(__)~34a568.md) — Adds a time interval to this date.
- [`addingTimeInterval(_:)`](addingtimeinterval(__)~412366.md) — Creates a new date value by adding a time interval to this date.
- [`+(_:_:)`](+(____)~18b903.md) — Returns a date with a specified amount of time added to it.
- [`+=(_:_:)`](+=(____)~89f1d4.md) — Adds a time interval to a date.
- [`-(_:_:)`](-(____)~1104cb.md) — Returns a `Date` with a specified amount of time subtracted from it.
- [`-=(_:_:)`](-=(____)~cf2fc6.md) — Subtract a `TimeInterval` from a `Date`.
