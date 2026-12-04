---
title: "distance(to:)"
path: /documentation/foundation/date/distance(to:)
url: https://developer.apple.com/documentation/foundation/date/distance(to:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# distance(to:)

*Instance Method*

Returns the distance from this date to another date, specified as a time interval.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func distance(to other: Date) -> TimeInterval
```

## Parameters

- `other`: Another date.

## Return Value

The distance from this date to the other date, as a [`TimeInterval`](../timeinterval.md).

## See Also

### Comparing Dates

- [`==(_:_:)`](==(____)~01cdb1.md) — Returns true if the two `Date` values represent the same point in time.
- [`>(_:_:)`](_(____)-880ns~9562ea.md) — Returns true if the left hand `Date` is later in time than the right hand `Date`.
- [`>=(_:_:)`](_=(____)-9dues~ef77c5.md) — Returns true if the left hand `Date` is later in time than or equal to the right hand `Date`.
- [`<(_:_:)`](_(____)-42kro~684a21.md) — Returns true if the left hand `Date` is earlier in time than the right hand `Date`.
- [`<=(_:_:)`](_=(____)-9co12~c22e1b.md) — Returns true if the left hand `Date` is earlier in time than or equal to the right hand `Date`.
- [`compare(_:)`](compare(__)~fdc881.md) — Compares another date to this one.
