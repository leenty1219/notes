---
title: "init(timeInterval:since:)"
path: /documentation/foundation/date/init(timeinterval:since:)
url: https://developer.apple.com/documentation/foundation/date/init(timeinterval:since:)
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(timeInterval:since:)

*Initializer*

Creates a date value initialized relative to another given date by a given number of seconds.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(timeInterval: TimeInterval, since date: Date)
```

## Parameters

- `timeInterval`: The number of seconds to add to `date`. A negative value means the receiver will be earlier than `date`.
- `date`: The reference date.

## See Also

### Creating a Date

- [`init()`](init().md) — Creates a date value initialized to the current date and time.
- [`init(timeIntervalSinceNow:)`](init(timeintervalsincenow_)~7a602a.md) — Creates a date value initialized relative to the current date and time by a given number of seconds.
- [`init(timeIntervalSinceReferenceDate:)`](init(timeintervalsincereferencedate_)~51d617.md) — Creates a date value initialized relative to 00:00:00 UTC on 1 January 2001 by a given number of seconds.
- [`init(timeIntervalSince1970:)`](init(timeintervalsince1970_)~d94a6b.md) — Creates a date value initialized relative to 00:00:00 UTC on 1 January 1970 by a given number of seconds.
