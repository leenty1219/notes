---
title: "CFGregorianDateIsValid(_:_:)"
path: /documentation/corefoundation/cfgregoriandateisvalid(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfgregoriandateisvalid(_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# CFGregorianDateIsValid(_:_:)

*Function*

Checks the specified fields of a CFGregorianDate structure for valid values.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func CFGregorianDateIsValid(_ gdate: CFGregorianDate, _ unitFlags: CFOptionFlags) -> Bool
```

## Parameters

- `gdate`: The CFGregorianDate structure whose fields to validate.
- `unitFlags`: A mask that specifies which Gregorian unit fields to validate. See [`CFGregorianUnitFlags`](cfgregorianunitflags.md) for a list of values from which to construct the mask.

## Return Value

`true` if the specified fields are valid, otherwise `false`.

## See Also

### Core Foundation Time Utilities Miscellaneous Functions

- [`CFAbsoluteTimeAddGregorianUnits(_:_:_:)`](cfabsolutetimeaddgregorianunits(______)~33be9e.md) — Adds a time interval, expressed as Gregorian units, to a given absolute time. *(deprecated)*
- [`CFAbsoluteTimeGetCurrent()`](cfabsolutetimegetcurrent().md) — Returns the current system absolute time.
- [`CFAbsoluteTimeGetDayOfWeek(_:_:)`](cfabsolutetimegetdayofweek(____)~ef0692.md) — Returns an integer representing the day of the week indicated by the specified absolute time. *(deprecated)*
- [`CFAbsoluteTimeGetDayOfYear(_:_:)`](cfabsolutetimegetdayofyear(____)~8a00a1.md) — Returns an integer representing the day of the year indicated by the specified absolute time. *(deprecated)*
- [`CFAbsoluteTimeGetDifferenceAsGregorianUnits(_:_:_:_:)`](cfabsolutetimegetdifferenceasgregorianunits(________)~a131dc.md) — Computes the time difference between two specified absolute times and returns the result as an interval in Gregorian units. *(deprecated)*
- [`CFAbsoluteTimeGetGregorianDate(_:_:)`](cfabsolutetimegetgregoriandate(____)~102ca0.md) — Converts an absolute time value into a Gregorian date. *(deprecated)*
- [`CFAbsoluteTimeGetWeekOfYear(_:_:)`](cfabsolutetimegetweekofyear(____)~4fb277.md) — Returns an integer representing the week of the year indicated by the specified absolute time. *(deprecated)*
- [`CFGregorianDateGetAbsoluteTime(_:_:)`](cfgregoriandategetabsolutetime(____)~fee770.md) — Converts a Gregorian date value into an absolute time value. *(deprecated)*
