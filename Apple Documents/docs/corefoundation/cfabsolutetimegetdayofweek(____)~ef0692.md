---
title: "CFAbsoluteTimeGetDayOfWeek(_:_:)"
path: /documentation/corefoundation/cfabsolutetimegetdayofweek(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfabsolutetimegetdayofweek(_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# CFAbsoluteTimeGetDayOfWeek(_:_:)

*Function*

Returns an integer representing the day of the week indicated by the specified absolute time.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func CFAbsoluteTimeGetDayOfWeek(_ at: CFAbsoluteTime, _ tz: CFTimeZone!) -> Int32
```

## Parameters

- `at`: The absolute time to convert.
- `tz`: The time zone to use for time correction. Pass `NULL` for GMT.

## Return Value

An integer (`1-7`) representing the day of the week specified by `at`. Per ISO-8601, Monday is represented by `1`, Tuesday by `2`, and so on.

## See Also

### Core Foundation Time Utilities Miscellaneous Functions

- [`CFAbsoluteTimeAddGregorianUnits(_:_:_:)`](cfabsolutetimeaddgregorianunits(______)~33be9e.md) — Adds a time interval, expressed as Gregorian units, to a given absolute time. *(deprecated)*
- [`CFAbsoluteTimeGetCurrent()`](cfabsolutetimegetcurrent().md) — Returns the current system absolute time.
- [`CFAbsoluteTimeGetDayOfYear(_:_:)`](cfabsolutetimegetdayofyear(____)~8a00a1.md) — Returns an integer representing the day of the year indicated by the specified absolute time. *(deprecated)*
- [`CFAbsoluteTimeGetDifferenceAsGregorianUnits(_:_:_:_:)`](cfabsolutetimegetdifferenceasgregorianunits(________)~a131dc.md) — Computes the time difference between two specified absolute times and returns the result as an interval in Gregorian units. *(deprecated)*
- [`CFAbsoluteTimeGetGregorianDate(_:_:)`](cfabsolutetimegetgregoriandate(____)~102ca0.md) — Converts an absolute time value into a Gregorian date. *(deprecated)*
- [`CFAbsoluteTimeGetWeekOfYear(_:_:)`](cfabsolutetimegetweekofyear(____)~4fb277.md) — Returns an integer representing the week of the year indicated by the specified absolute time. *(deprecated)*
- [`CFGregorianDateGetAbsoluteTime(_:_:)`](cfgregoriandategetabsolutetime(____)~fee770.md) — Converts a Gregorian date value into an absolute time value. *(deprecated)*
- [`CFGregorianDateIsValid(_:_:)`](cfgregoriandateisvalid(____)~af6eea.md) — Checks the specified fields of a CFGregorianDate structure for valid values. *(deprecated)*
