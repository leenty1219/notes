---
title: "CFGregorianDate"
path: /documentation/corefoundation/cfgregoriandate
url: https://developer.apple.com/documentation/corefoundation/cfgregoriandate
kind: struct
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# CFGregorianDate

*Structure*

Structure used to represent a point in time using the Gregorian calendar.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
struct CFGregorianDate
```

## Overview

[`CFGregorianDate`](cfgregoriandate.md) is implemented using the smallest data type appropriate for the range of possible values. For example, there are only 12 months in the Gregorian year, so there is no need to use an integer type larger than 8 bits. To represent a time interval in Gregorian units, use a [`CFGregorianUnits`](cfgregorianunits.md).

The month and day units are 1-based: the index for January is 1, and the index for the first day of the month is 1.

## Topics

### Initializers

- [`init()`](cfgregoriandate/init().md) *(deprecated)*
- [`init(year:month:day:hour:minute:second:)`](cfgregoriandate/init(year_month_day_hour_minute_second_)~d6ac7b.md) *(deprecated)*

### Instance Properties

- [`day`](cfgregoriandate/day.md) *(deprecated)*
- [`hour`](cfgregoriandate/hour.md) *(deprecated)*
- [`minute`](cfgregoriandate/minute.md) *(deprecated)*
- [`month`](cfgregoriandate/month.md) *(deprecated)*
- [`second`](cfgregoriandate/second.md) *(deprecated)*
- [`year`](cfgregoriandate/year.md) *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Data Types

- [`CFAbsoluteTime`](cfabsolutetime.md) — Type used to represent a specific point in time relative to the absolute reference date of 1 Jan 2001 00:00:00 GMT.
- [`CFGregorianUnits`](cfgregorianunits.md) — Structure used to represent a time interval in Gregorian units. *(deprecated)*
- [`CFTimeInterval`](cftimeinterval.md) — Type used to represent elapsed time in seconds.
