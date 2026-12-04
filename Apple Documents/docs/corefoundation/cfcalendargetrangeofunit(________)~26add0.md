---
title: "CFCalendarGetRangeOfUnit(_:_:_:_:)"
path: /documentation/corefoundation/cfcalendargetrangeofunit(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcalendargetrangeofunit(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCalendarGetRangeOfUnit(_:_:_:_:)

*Function*

Returns the range of values that one unit can take on within a larger unit during which a specific absolute time occurs.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCalendarGetRangeOfUnit(_ calendar: CFCalendar!, _ smallerUnit: CFCalendarUnit, _ biggerUnit: CFCalendarUnit, _ at: CFAbsoluteTime) -> CFRange
```

## Parameters

- `calendar`: The calendar to examine.
- `smallerUnit`: A calendar unit. For valid values see [`CFCalendarUnit`](cfcalendarunit.md).
- `biggerUnit`: A calendar unit. For valid values see [`CFCalendarUnit`](cfcalendarunit.md).
- `at`: An absolute time.

## Return Value

The range of values that the calendar unit specified by `smallerUnit` can take on within the calendar unit specified by `biggerUnit` that includes the absolute time `at`. For example, the range the Day unit can take on in the Month in which the absolute time lies.

## Discussion

If `biggerUnit` is not logically bigger than `smallerUnit` in the calendar, or the given combination of units does not make sense (or is a computation which is undefined), the result is `{kCFNotFound, kCFNotFound`}.

## See Also

### Getting Ranges of Units

- [`CFCalendarGetOrdinalityOfUnit(_:_:_:_:)`](cfcalendargetordinalityofunit(________)~a1ca85.md) — Returns the ordinal number of a calendrical unit within a larger unit at a specified absolute time.
- [`CFCalendarGetTimeRangeOfUnit(_:_:_:_:_:)`](cfcalendargettimerangeofunit(__________)~67f330.md) — Returns by reference the start time and duration of a given calendar unit that contains a given absolute time.
- [`CFCalendarGetMaximumRangeOfUnit(_:_:)`](cfcalendargetmaximumrangeofunit(____)~37a2db.md) — Returns the maximum range limits of the values that a specified unit can take on in a given calendar.
- [`CFCalendarGetMinimumRangeOfUnit(_:_:)`](cfcalendargetminimumrangeofunit(____)~61de81.md) — Returns the minimum range limits of the values that a specified unit can take on in a given calendar.
