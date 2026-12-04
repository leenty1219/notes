---
title: "dateWithTimeIntervalSinceNow:"
path: /documentation/foundation/nsdate/datewithtimeintervalsincenow:
url: https://developer.apple.com/documentation/foundation/nsdate/datewithtimeintervalsincenow:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dateWithTimeIntervalSinceNow:

*Type Method*

Creates and returns a date object set to a given number of seconds from the current date and time.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) dateWithTimeIntervalSinceNow:(NSTimeInterval) secs;
```

## Parameters

- `secs`: The number of seconds from the current date and time for the new date. Use a negative value to specify a date before the current date.

## Return Value

An `NSDate` object set to `secs` seconds from the current date and time.

## See Also

### Related Documentation

- [`init(timeIntervalSinceNow:)`](init(timeintervalsincenow_)~7a602a.md) — Returns a date object initialized relative to the current date and time by a given number of seconds.

### Creating a Date

- [`date`](date.md) — Creates and returns a new date object set to the current date and time.
- [`dateWithTimeIntervalSinceReferenceDate:`](datewithtimeintervalsincereferencedate_~e40f8e.md) — Creates and returns a date object set to a given number of seconds from 00:00:00 UTC on 1 January 2001.
- [`dateWithTimeIntervalSince1970:`](datewithtimeintervalsince1970_~2c1ead.md) — Creates and returns a date object set to the given number of seconds from 00:00:00 UTC on 1 January 1970.
