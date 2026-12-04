---
title: "CFGregorianUnits"
path: /documentation/corefoundation/cfgregorianunits
url: https://developer.apple.com/documentation/corefoundation/cfgregorianunits
kind: struct
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# CFGregorianUnits

*Structure*

Structure used to represent a time interval in Gregorian units.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
struct CFGregorianUnits
```

## Overview

A CFGregorianUnits is used to represent arbitrary time *intervals* (to represent a point in time using Gregorian units, use a [`CFGregorianDate`](cfgregoriandate.md)). Each field can take values up to the maximum possible for its data type. Negative values are also valid.

## Topics

### Initializers

- [`init()`](cfgregorianunits/init().md) *(deprecated)*
- [`init(years:months:days:hours:minutes:seconds:)`](cfgregorianunits/init(years_months_days_hours_minutes_seconds_)~501f82.md) *(deprecated)*

### Instance Properties

- [`days`](cfgregorianunits/days.md) *(deprecated)*
- [`hours`](cfgregorianunits/hours.md) *(deprecated)*
- [`minutes`](cfgregorianunits/minutes.md) *(deprecated)*
- [`months`](cfgregorianunits/months.md) *(deprecated)*
- [`seconds`](cfgregorianunits/seconds.md) *(deprecated)*
- [`years`](cfgregorianunits/years.md) *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Data Types

- [`CFAbsoluteTime`](cfabsolutetime.md) — Type used to represent a specific point in time relative to the absolute reference date of 1 Jan 2001 00:00:00 GMT.
- [`CFGregorianDate`](cfgregoriandate.md) — Structure used to represent a point in time using the Gregorian calendar. *(deprecated)*
- [`CFTimeInterval`](cftimeinterval.md) — Type used to represent elapsed time in seconds.
