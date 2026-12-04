---
title: "init()"
path: /documentation/foundation/nsdate/init()
url: https://developer.apple.com/documentation/foundation/nsdate/init()
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init()

*Initializer*

Returns a date object initialized to the current date and time.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init()
```

## Return Value

An `NSDate` object initialized to the current date and time.

## Discussion

This method is a designated initializer for `NSDate`.

## See Also

### Initializing a Date

- [`init(timeIntervalSinceNow:)`](init(timeintervalsincenow_)~7a602a.md) — Returns a date object initialized relative to the current date and time by a given number of seconds.
- [`init(timeIntervalSinceReferenceDate:)`](init(timeintervalsincereferencedate_)~51d617.md) — Returns a date object initialized relative to 00:00:00 UTC on 1 January 2001 by a given number of seconds.
- [`init(timeIntervalSince1970:)`](init(timeintervalsince1970_)~d94a6b.md) — Returns a date object initialized relative to 00:00:00 UTC on 1 January 1970 by a given number of seconds.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Returns a date object initialized from data in the given unarchiver.
