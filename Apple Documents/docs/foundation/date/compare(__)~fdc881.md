---
title: "compare(_:)"
path: /documentation/foundation/date/compare(_:)
url: https://developer.apple.com/documentation/foundation/date/compare(_:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# compare(_:)

*Instance Method*

Compares another date to this one.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func compare(_ other: Date) -> ComparisonResult
```

## Parameters

- `other`: Another date.

## See Also

### Comparing Dates

- [`==(_:_:)`](==(____)~01cdb1.md) — Returns true if the two `Date` values represent the same point in time.
- [`>(_:_:)`](_(____)-880ns~9562ea.md) — Returns true if the left hand `Date` is later in time than the right hand `Date`.
- [`>=(_:_:)`](_=(____)-9dues~ef77c5.md) — Returns true if the left hand `Date` is later in time than or equal to the right hand `Date`.
- [`<(_:_:)`](_(____)-42kro~684a21.md) — Returns true if the left hand `Date` is earlier in time than the right hand `Date`.
- [`<=(_:_:)`](_=(____)-9co12~c22e1b.md) — Returns true if the left hand `Date` is earlier in time than or equal to the right hand `Date`.
- [`distance(to:)`](distance(to_)~55ea9d.md) — Returns the distance from this date to another date, specified as a time interval.
