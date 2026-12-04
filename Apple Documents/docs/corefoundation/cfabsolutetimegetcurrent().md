---
title: "CFAbsoluteTimeGetCurrent()"
path: /documentation/corefoundation/cfabsolutetimegetcurrent()
url: https://developer.apple.com/documentation/corefoundation/cfabsolutetimegetcurrent()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAbsoluteTimeGetCurrent()

*Function*

Returns the current system absolute time.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAbsoluteTimeGetCurrent() -> CFAbsoluteTime
```

## Return Value

The current absolute time.

## Discussion

Absolute time is measured in seconds relative to the absolute reference date of Jan 1 2001 00:00:00 GMT. A positive value represents a date after the reference date, a negative value represents a date before it. For example, the absolute time `-32940326` is equivalent to December 16th, 1999 at 17:54:34. Repeated calls to this function do not guarantee monotonically increasing results. The system time may decrease due to synchronization with external time references or due to an explicit user change of the clock.

## See Also

### Core Foundation Time Utilities Miscellaneous Functions

- [`CFAbsoluteTimeAddGregorianUnits(_:_:_:)`](cfabsolutetimeaddgregorianunits(______)~33be9e.md) — Adds a time interval, expressed as Gregorian units, to a given absolute time. *(deprecated)*
- [`CFAbsoluteTimeGetDayOfWeek(_:_:)`](cfabsolutetimegetdayofweek(____)~ef0692.md) — Returns an integer representing the day of the week indicated by the specified absolute time. *(deprecated)*
- [`CFAbsoluteTimeGetDayOfYear(_:_:)`](cfabsolutetimegetdayofyear(____)~8a00a1.md) — Returns an integer representing the day of the year indicated by the specified absolute time. *(deprecated)*
- [`CFAbsoluteTimeGetDifferenceAsGregorianUnits(_:_:_:_:)`](cfabsolutetimegetdifferenceasgregorianunits(________)~a131dc.md) — Computes the time difference between two specified absolute times and returns the result as an interval in Gregorian units. *(deprecated)*
- [`CFAbsoluteTimeGetGregorianDate(_:_:)`](cfabsolutetimegetgregoriandate(____)~102ca0.md) — Converts an absolute time value into a Gregorian date. *(deprecated)*
- [`CFAbsoluteTimeGetWeekOfYear(_:_:)`](cfabsolutetimegetweekofyear(____)~4fb277.md) — Returns an integer representing the week of the year indicated by the specified absolute time. *(deprecated)*
- [`CFGregorianDateGetAbsoluteTime(_:_:)`](cfgregoriandategetabsolutetime(____)~fee770.md) — Converts a Gregorian date value into an absolute time value. *(deprecated)*
- [`CFGregorianDateIsValid(_:_:)`](cfgregoriandateisvalid(____)~af6eea.md) — Checks the specified fields of a CFGregorianDate structure for valid values. *(deprecated)*
