---
title: "Calendar"
path: /documentation/foundation/calendar
url: https://developer.apple.com/documentation/foundation/calendar
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Calendar

*Structure*

A definition of the relationships between calendar units and absolute points in time, providing features for calculation and comparison of dates.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Calendar
```

## Overview

`Calendar` encapsulates information about systems of reckoning time in which the beginning, length, and divisions of a year are defined. It provides information about the calendar and support for calendrical computations such as determining the range of a given calendrical unit and adding units to a given absolute time.

## Topics

### Creating a Calendar

- [`Calendar.Identifier`](calendar/identifier-swift.enum.md) — An enumeration for the available calendars.

### Getting the User’s Calendar

- [`autoupdatingCurrent`](calendar/autoupdatingcurrent.md) — A calendar that tracks changes to user’s preferred calendar.
- [`current`](calendar/current.md) — The user’s current calendar.

### Extracting Components

- [`date(_:matchesComponents:)`](calendar/date(__matchescomponents_)~dae327.md) — Determines if the date has all of the specified date components.
- [`component(_:from:)`](calendar/component(__from_)~0275d3.md) — Returns the value for one component of a date.
- [`dateComponents(_:from:)`](calendar/datecomponents(__from_)~cc8f95.md) — Returns all the date components of a date, using the calendar time zone.
- [`dateComponents(_:from:to:)`](calendar/datecomponents(__from_to_)-2kcg~ac8591.md) — Returns the difference between two dates.
- [`dateComponents(_:from:to:)`](calendar/datecomponents(__from_to_)-5g20t~a8d9dd.md) — Returns the difference between two dates specified as `DateComponents`.
- [`dateComponents(in:from:)`](calendar/datecomponents(in_from_)~8689a4.md) — Returns all the date components of a date, as if in a given time zone (instead of the `Calendar` time zone).
- [`Calendar.Component`](calendar/component.md) — An enumeration for the various components of a calendar date.

### Getting Calendar Information

- [`identifier`](calendar/identifier-swift.property.md) — The identifier of the calendar.
- [`locale`](calendar/locale.md) — The locale of the calendar.
- [`firstWeekday`](calendar/firstweekday.md) — The first day of the week for the calendar.
- [`minimumDaysInFirstWeek`](calendar/minimumdaysinfirstweek.md) — The number of minimum days in the first week.
- [`timeZone`](calendar/timezone.md) — The time zone of the calendar.
- [`maximumRange(of:)`](calendar/maximumrange(of_)~74fc5a.md) — The maximum range limits of the values that a given component can take on.
- [`minimumRange(of:)`](calendar/minimumrange(of_)~cdf6cc.md) — Returns the minimum range limits of the values that a given component can take on.
- [`ordinality(of:in:for:)`](calendar/ordinality(of_in_for_)~887df6.md) — Returns, for a given absolute time, the ordinal number of a smaller calendar component (such as a day) within a specified larger calendar component (such as a week).
- [`range(of:in:for:)`](calendar/range(of_in_for_)~4b3c67.md) — Returns the range of absolute time values that a smaller calendar component (such as a day) can take on in a larger calendar component (such as a month) that includes a specified absolute time.

### Scanning Dates

- [`startOfDay(for:)`](calendar/startofday(for_)~086336.md) — Returns the first moment of a given Date, as a Date.
- [`enumerateDates(startingAfter:matching:matchingPolicy:repeatedTimePolicy:direction:using:)`](calendar/enumeratedates(startingafter_matching_matchingpolicy_repeatedtimepolicy_direction_using_)~0f238b.md) — Computes the dates which match (or most closely match) a given set of components, and calls the closure once for each of them, until the enumeration is stopped.
- [`nextDate(after:matching:matchingPolicy:repeatedTimePolicy:direction:)`](calendar/nextdate(after_matching_matchingpolicy_repeatedtimepolicy_direction_)~26a4f8.md) — Computes the next date which matches (or most closely matches) a given set of components.
- [`Calendar.MatchingPolicy`](calendar/matchingpolicy.md) — A hint to the search algorithm to control the method used for searching for dates.
- [`Calendar.RepeatedTimePolicy`](calendar/repeatedtimepolicy.md) — Determines which result to use when a time is repeated on a day in a calendar (for example, during a daylight saving transition when the times between 2:00am and 3:00am may happen twice).

### Calculating Dates from Components

- [`date(from:)`](calendar/date(from_)~6375df.md) — Returns a date created from the specified components.
- [`date(byAdding:to:wrappingComponents:)`](calendar/date(byadding_to_wrappingcomponents_)~76adc6.md) — Returns a new `Date` representing the date calculated by adding components to a given date.
- [`date(byAdding:value:to:wrappingComponents:)`](calendar/date(byadding_value_to_wrappingcomponents_)~6c6229.md) — Returns a new `Date` representing the date calculated by adding an amount of a specific component to a given date.
- [`date(bySetting:value:of:)`](calendar/date(bysetting_value_of_)~81ec1e.md) — Returns a new `Date` representing the date calculated by setting a specific component to a given time, and trying to keep lower components the same.  If the component already has that value, this may result in a date which is the same as...
- [`date(bySettingHour:minute:second:of:matchingPolicy:repeatedTimePolicy:direction:)`](calendar/date(bysettinghour_minute_second_of_matchingpolicy_repeatedtimepolicy_direction_)~4afb24.md) — Returns a new `Date` representing the date calculated by setting hour, minute, and second to a given time on a specified `Date`.

### Calculating Intervals

- [`dateInterval(of:for:)`](calendar/dateinterval(of_for_)~fe7fdc.md) — Returns the starting time and duration of a given calendar component that contains a given date.
- [`dateInterval(of:start:interval:for:)`](calendar/dateinterval(of_start_interval_for_)~62e896.md) — Returns, via two inout parameters, the starting time and duration of a given calendar component that contains a given date.
- [`dateIntervalOfWeekend(containing:)`](calendar/dateintervalofweekend(containing_)~bda4d5.md) — Returns a `DateInterval` of the weekend contained by the given date, or `nil` if the date is not in a weekend.
- [`dateIntervalOfWeekend(containing:start:interval:)`](calendar/dateintervalofweekend(containing_start_interval_)~ca87fe.md) — Find the range of the weekend around the given date, returned via two by-reference parameters.
- [`nextWeekend(startingAfter:direction:)`](calendar/nextweekend(startingafter_direction_)~e0717e.md) — Returns a `DateInterval` of the next weekend, which starts strictly after the given date.
- [`nextWeekend(startingAfter:start:interval:direction:)`](calendar/nextweekend(startingafter_start_interval_direction_)~62d84e.md) — Returns the range of the next weekend via two inout parameters. The weekend starts strictly after the given date.
- [`Calendar.SearchDirection`](calendar/searchdirection.md) — The direction in time to search.

### Comparing Dates

- [`compare(_:to:toGranularity:)`](calendar/compare(__to_togranularity_)~69536b.md) — Compares two dates down to the specified component.
- [`isDate(_:equalTo:toGranularity:)`](calendar/isdate(__equalto_togranularity_)~6e62e6.md) — Returns a Boolean value indicating whether two dates are equal down to the specified component.
- [`isDate(_:inSameDayAs:)`](calendar/isdate(__insamedayas_)~684900.md) — Returns a Boolean value indicating whether a date is within the same day as another date.
- [`isDateInToday(_:)`](calendar/isdateintoday(__)~b9ef78.md) — Returns a Boolean value indicating whether the given date is within today.
- [`isDateInTomorrow(_:)`](calendar/isdateintomorrow(__)~18aafd.md) — Returns a Boolean value indicating whether the given date is within tomorrow.
- [`isDateInYesterday(_:)`](calendar/isdateinyesterday(__)~32b1b6.md) — Returns a Boolean value indicating whether the given date is within yesterday.
- [`isDateInWeekend(_:)`](calendar/isdateinweekend(__)~6a5446.md) — Returns a Boolean value indicating whether the given date is within a weekend period.

### Getting AM and PM symbols

- [`amSymbol`](calendar/amsymbol.md) — The symbol used to represent “AM”, localized to the Calendar’s `locale`.
- [`pmSymbol`](calendar/pmsymbol.md) — The symbol used to represent “PM”, localized to the Calendar’s `locale`.

### Getting Weekday Symbols

- [`weekdaySymbols`](calendar/weekdaysymbols.md) — A list of weekdays in this calendar, localized to the Calendar’s `locale`.
- [`shortWeekdaySymbols`](calendar/shortweekdaysymbols.md) — A list of shorter-named weekdays in this calendar, localized to the Calendar’s `locale`.
- [`veryShortWeekdaySymbols`](calendar/veryshortweekdaysymbols.md) — A list of very-shortly-named weekdays in this calendar, localized to the Calendar’s `locale`.
- [`standaloneWeekdaySymbols`](calendar/standaloneweekdaysymbols.md) — A list of standalone weekday names in this calendar, localized to the Calendar’s `locale`.
- [`shortStandaloneWeekdaySymbols`](calendar/shortstandaloneweekdaysymbols.md) — A list of shorter-named standalone weekdays in this calendar, localized to the Calendar’s `locale`.
- [`veryShortStandaloneWeekdaySymbols`](calendar/veryshortstandaloneweekdaysymbols.md) — A list of very-shortly-named weekdays in this calendar, localized to the Calendar’s `locale`.

### Getting Month Symbols

- [`monthSymbols`](calendar/monthsymbols.md) — A list of months in this calendar, localized to the Calendar’s `locale`.
- [`shortMonthSymbols`](calendar/shortmonthsymbols.md) — A list of shorter-named months in this calendar, localized to the Calendar’s `locale`.
- [`veryShortMonthSymbols`](calendar/veryshortmonthsymbols.md) — A list of very-shortly-named months in this calendar, localized to the Calendar’s `locale`.
- [`standaloneMonthSymbols`](calendar/standalonemonthsymbols.md) — A list of standalone months in this calendar, localized to the Calendar’s `locale`.
- [`shortStandaloneMonthSymbols`](calendar/shortstandalonemonthsymbols.md) — A list of shorter-named standalone months in this calendar, localized to the Calendar’s `locale`.
- [`veryShortStandaloneMonthSymbols`](calendar/veryshortstandalonemonthsymbols.md) — A list of very-shortly-named standalone months in this calendar, localized to the Calendar’s `locale`.

### Getting Quarter Symbols

- [`quarterSymbols`](calendar/quartersymbols.md) — A list of quarter names in this calendar, localized to the Calendar’s `locale`.
- [`shortQuarterSymbols`](calendar/shortquartersymbols.md) — A list of shorter-named quarters in this calendar, localized to the Calendar’s `locale`.
- [`standaloneQuarterSymbols`](calendar/standalonequartersymbols.md) — A list of standalone quarter names in this calendar, localized to the Calendar’s `locale`.
- [`shortStandaloneQuarterSymbols`](calendar/shortstandalonequartersymbols.md) — A list of shorter-named standalone quarters in this calendar, localized to the Calendar’s `locale`.

### Getting Era Symbols

- [`eraSymbols`](calendar/erasymbols.md) — A list of eras in this calendar, localized to the Calendar’s `locale`.
- [`longEraSymbols`](calendar/longerasymbols.md) — A list of longer-named eras in this calendar, localized to the Calendar’s `locale`.

### Working with notification messages

- [`Calendar.CalendarDayChangedMessage`](calendar/calendardaychangedmessage.md) — A message sent by a calendar when the system’s calendar day changes, as determined by the system calendar, locale, and time zone.

### Using Reference Types

- [`NSCalendar`](nscalendar.md) — A definition of the relationships between calendar units and absolute points in time, providing features for calculation and comparison of dates.

### Structures

- [`Calendar.RecurrenceRule`](calendar/recurrencerule.md) — A rule which specifies how often an event should repeat in the future

### Initializers

- [`init(identifier:)`](calendar/init(identifier_)~f2299b.md) — Returns a new Calendar.

### Instance Methods

- [`dates(byAdding:startingAt:in:wrappingComponents:)`](calendar/dates(byadding_startingat_in_wrappingcomponents_)~4f816d.md) — Returns a sequence of `Date`s, calculated by repeatedly adding an amount of `DateComponents` to a starting `Date` and then to each subsequent result. If a range is supplied, the sequence terminates if the next result is not contained in ...
- [`dates(byAdding:value:startingAt:in:wrappingComponents:)`](calendar/dates(byadding_value_startingat_in_wrappingcomponents_)~6a6fb4.md) — Returns a sequence of `Date`s, calculated by adding a scaled amount of `Calendar.Component`s to a starting `Date`. If a range is supplied, the sequence terminates if the next result is not contained in the range. The starting point does ...
- [`dates(byMatching:startingAt:in:matchingPolicy:repeatedTimePolicy:direction:)`](calendar/dates(bymatching_startingat_in_matchingpolicy_repeatedtimepolicy_direction_)~789fe1.md) — Computes the dates which match (or most closely match) a given set of components, returned as a `Sequence`.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`ReferenceConvertible`](referenceconvertible.md) — A decoration applied to types that are backed by a Foundation reference type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Calendrical Calculations

- [`DateComponents`](datecomponents.md) — A date or time specified in terms of units (such as year, month, day, hour, and minute) to be evaluated in a calendar system and time zone.
- [`TimeZone`](timezone.md) — Information about standard time conventions associated with a specific geopolitical region.
