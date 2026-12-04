---
title: "allowedUnits"
path: /documentation/foundation/datecomponentsformatter/allowedunits
url: https://developer.apple.com/documentation/foundation/datecomponentsformatter/allowedunits
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# allowedUnits

*Instance Property*

The bitmask of calendrical units such as day and month to include in the output string.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var allowedUnits: NSCalendar.Unit { get set }
```

## Discussion

The allowed calendar units are:

- [`year`](../nscalendar/unit/year.md)
- [`month`](../nscalendar/unit/month.md)
- [`weekOfMonth`](../nscalendar/unit/weekofmonth.md)
- [`day`](../nscalendar/unit/day.md)
- [`hour`](../nscalendar/unit/hour.md)
- [`minute`](../nscalendar/unit/minute.md)
- [`second`](../nscalendar/unit/second.md)

Assigning any other calendar units to this property results in an exception.

## See Also

### Configuring the Formatter Options

- [`allowsFractionalUnits`](allowsfractionalunits.md) — A Boolean indicating whether non-integer units may be used for values.
- [`calendar`](calendar.md) — The default calendar to use when formatting date components.
- [`collapsesLargestUnit`](collapseslargestunit.md) — A Boolean value indicating whether to collapse the largest unit into smaller units when a certain threshold is met.
- [`includesApproximationPhrase`](includesapproximationphrase.md) — A Boolean value indicating whether the resulting phrase reflects an inexact time value.
- [`includesTimeRemainingPhrase`](includestimeremainingphrase.md) — A Boolean value indicating whether output strings reflect the amount of time remaining.
- [`maximumUnitCount`](maximumunitcount.md) — The maximum number of time units to include in the output string.
- [`unitsStyle`](unitsstyle-swift.property.md) — The formatting style for unit names.
- [`zeroFormattingBehavior`](zeroformattingbehavior-swift.property.md) — The formatting style for units whose value is 0.
