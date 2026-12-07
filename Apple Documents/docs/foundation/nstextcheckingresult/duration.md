---
title: "duration"
path: /documentation/foundation/nstextcheckingresult/duration
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/duration
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# duration

*Instance Property*

The duration component of a type checking result.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var duration: TimeInterval { get }
```

## See Also

### Text Checking Results for Dates and Times

- [`dateCheckingResult(range:date:)`](datecheckingresult(range_date_)~cae3ae.md) — Creates and returns a text checking result with the specified date.
- [`dateCheckingResult(range:date:timeZone:duration:)`](datecheckingresult(range_date_timezone_duration_)~ff0b9d.md) — Creates and returns a text checking result with the specified date, time zone, and duration.
- [`date`](date.md) — The date component of a type checking result.
- [`timeZone`](timezone.md) — The time zone component of a type checking result.
