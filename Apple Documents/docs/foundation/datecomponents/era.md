---
title: "era"
path: /documentation/foundation/datecomponents/era
url: https://developer.apple.com/documentation/foundation/datecomponents/era
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# era

*Instance Property*

An era or count of eras.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var era: Int? { get set }
```

## Discussion

> **Note**
>
>  This value is interpreted in the context of the calendar in which it is used.

## See Also

### Accessing Months and Years

- [`year`](year.md) — A year or count of years.
- [`yearForWeekOfYear`](yearforweekofyear.md) — The year corresponding to a week-counting week.
- [`quarter`](quarter.md) — A quarter or count of quarters.
- [`month`](month.md) — A month or count of months.
- [`isLeapMonth`](isleapmonth.md) — Set to true if these components represent a leap month.
