---
title: "CFCalendarGetMaximumRangeOfUnit(_:_:)"
path: /documentation/corefoundation/cfcalendargetmaximumrangeofunit(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcalendargetmaximumrangeofunit(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCalendarGetMaximumRangeOfUnit(_:_:)

*Function*

Returns the maximum range limits of the values that a specified unit can take on in a given calendar.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCalendarGetMaximumRangeOfUnit(_ calendar: CFCalendar!, _ unit: CFCalendarUnit) -> CFRange
```

## Parameters

- `calendar`: The calendar to examine.
- `unit`: A calendar unit. For valid values see [`CFCalendarUnit`](cfcalendarunit.md).

## Return Value

The maximum range limits of the values that the specified unit can take on in `calendar`. For example, in the Gregorian calendar the maximum ranges for the Day unit is 1-31.

## See Also

### Getting Ranges of Units

- [`CFCalendarGetRangeOfUnit(_:_:_:_:)`](cfcalendargetrangeofunit(________)~26add0.md) — Returns the range of values that one unit can take on within a larger unit during which a specific absolute time occurs.
- [`CFCalendarGetOrdinalityOfUnit(_:_:_:_:)`](cfcalendargetordinalityofunit(________)~a1ca85.md) — Returns the ordinal number of a calendrical unit within a larger unit at a specified absolute time.
- [`CFCalendarGetTimeRangeOfUnit(_:_:_:_:_:)`](cfcalendargettimerangeofunit(__________)~67f330.md) — Returns by reference the start time and duration of a given calendar unit that contains a given absolute time.
- [`CFCalendarGetMinimumRangeOfUnit(_:_:)`](cfcalendargetminimumrangeofunit(____)~61de81.md) — Returns the minimum range limits of the values that a specified unit can take on in a given calendar.
