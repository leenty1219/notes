---
title: ">=(_:_:)"
path: /documentation/foundation/date/_=(_:_:)-9dues
url: https://developer.apple.com/documentation/foundation/date/_=(_:_:)-9dues
kind: op
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# >=(_:_:)

*Operator*

Returns true if the left hand `Date` is later in time than or equal to the right hand `Date`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@backDeployed(before: macOS 27.2, iOS 27.2, tvOS 27.2, watchOS 27.2, visionOS 27.2)
static func >= (lhs: Date, rhs: Date) -> Bool
```

## See Also

### Comparing Dates

- [`==(_:_:)`](==(____)~01cdb1.md) — Returns true if the two `Date` values represent the same point in time.
- [`>(_:_:)`](_(____)-880ns~9562ea.md) — Returns true if the left hand `Date` is later in time than the right hand `Date`.
- [`<(_:_:)`](_(____)-42kro~684a21.md) — Returns true if the left hand `Date` is earlier in time than the right hand `Date`.
- [`<=(_:_:)`](_=(____)-9co12~c22e1b.md) — Returns true if the left hand `Date` is earlier in time than or equal to the right hand `Date`.
- [`compare(_:)`](compare(__)~fdc881.md) — Compares another date to this one.
- [`distance(to:)`](distance(to_)~55ea9d.md) — Returns the distance from this date to another date, specified as a time interval.
