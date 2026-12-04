---
title: "NSCalendar.Options"
path: /documentation/foundation/nscalendar/options
url: https://developer.apple.com/documentation/foundation/nscalendar/options
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCalendar.Options

*Structure*

The options for arithmetic operations involving calendars.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Options
```

## Topics

### Initializers

- [`init(rawValue:)`](options/init(rawvalue_)~856649.md)

### Constants

- [`wrapComponents`](options/wrapcomponents.md) — Specifies that the components specified for an `NSDateComponents` object should be incremented and wrap around to zero/one on overflow, but should not cause higher units to be incremented.
- [`matchStrictly`](options/matchstrictly.md) — Specifies that the operation should travel as far forward or backward as necessary looking for a match.
- [`searchBackwards`](options/searchbackwards.md) — Specifies that the operation should travel backwards to find the previous match before the given date.
- [`matchPreviousTimePreservingSmallerUnits`](options/matchprevioustimepreservingsmallerunits.md) — Specifies that, when there is no matching time before the end of the next instance of the next highest unit specified in the given `NSDateComponents` object, this method uses the *previous* existing value of the missing unit and preserve...
- [`matchNextTimePreservingSmallerUnits`](options/matchnexttimepreservingsmallerunits.md) — Specifies that, when there is no matching time before the end of the next instance of the next highest unit specified in the given `NSDateComponents` object, this method uses the *next* existing value of the missing unit and preserves th...
- [`matchNextTime`](options/matchnexttime.md) — Specifies that, when there is no matching time before the end of the next instance of the next highest unit specified in the given `NSDateComponents` object, this method uses the *next* existing value of the missing unit and *does not* p...
- [`matchFirst`](options/matchfirst.md) — Specifies that, if there are two or more matching times, the operation should return the first occurrence.
- [`matchLast`](options/matchlast.md) — Specifies that, if there are two or more matching times, the operation should return the last occurrence.
- [`NSWrapCalendarComponents`](../nswrapcalendarcomponents.md) — Specifies that the components specified for an `NSDateComponents` object should be incremented and wrap around to zero/one on overflow, but should not cause higher units to be incremented. *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Scanning Dates

- [`startOfDay(for:)`](startofday(for_)~086336.md) — Returns the first moment of a given date as a date instance.
- [`enumerateDates(startingAfter:matching:options:using:)`](enumeratedates(startingafter_matching_options_using_)~60b815.md) — Computes the dates that match (or most closely match) a given set of components, and calls the block once for each of them, until the enumeration is stopped.
- [`nextDate(after:matching:options:)`](nextdate(after_matching_options_)~65c8c0.md) — Returns the next date after a given date matching the given components.
- [`nextDate(after:matchingHour:minute:second:options:)`](nextdate(after_matchinghour_minute_second_options_)~eedbb4.md) — Returns the next date after a given date that matches the given hour, minute, and second, component values.
- [`nextDate(after:matching:value:options:)`](nextdate(after_matching_value_options_)~b63ded.md) — Returns the next date after a given date matching the given calendar unit value.
- [NSWrapCalendarComponents](../nswrapcalendarcomponents-api.md) — A legacy constant used to control overflow in date calculations.
