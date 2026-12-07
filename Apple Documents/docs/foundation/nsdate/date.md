---
title: "date"
path: /documentation/foundation/nsdate/date
url: https://developer.apple.com/documentation/foundation/nsdate/date
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# date

*Type Method*

Creates and returns a new date object set to the current date and time.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) date;
```

## Return Value

A new date object set to the current date and time.

## Discussion

This method uses the default initializer method for the class, [`init()`](init().md).

The following code sample shows how to use [`date`](date.md) to get the current date:

```objc
NSDate *today = [NSDate date];
```

## See Also

### Related Documentation

- [Date and Time Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DatesAndTimes/DatesAndTimes.html#//apple_ref/doc/uid/10000039i)
- [Property List Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/PropertyLists/Introduction/Introduction.html#//apple_ref/doc/uid/10000048i)

### Creating a Date

- [`dateWithTimeIntervalSinceNow:`](datewithtimeintervalsincenow_~6a4927.md) — Creates and returns a date object set to a given number of seconds from the current date and time.
- [`dateWithTimeIntervalSinceReferenceDate:`](datewithtimeintervalsincereferencedate_~e40f8e.md) — Creates and returns a date object set to a given number of seconds from 00:00:00 UTC on 1 January 2001.
- [`dateWithTimeIntervalSince1970:`](datewithtimeintervalsince1970_~2c1ead.md) — Creates and returns a date object set to the given number of seconds from 00:00:00 UTC on 1 January 1970.
