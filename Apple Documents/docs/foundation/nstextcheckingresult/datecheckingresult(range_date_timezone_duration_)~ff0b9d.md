---
title: "dateCheckingResult(range:date:timeZone:duration:)"
path: /documentation/foundation/nstextcheckingresult/datecheckingresult(range:date:timezone:duration:)
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/datecheckingresult(range:date:timezone:duration:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dateCheckingResult(range:date:timeZone:duration:)

*Type Method*

Creates and returns a text checking result with the specified date, time zone, and duration.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func dateCheckingResult(range: NSRange, date: Date, timeZone: TimeZone, duration: TimeInterval) -> NSTextCheckingResult
```

## Parameters

- `range`: The range of the detected result.
- `date`: The detected date.
- `timeZone`: The detected time zone.
- `duration`: The detected duration.

## Return Value

Returns an `NSTextCheckingResult` with the specified [`range`](range.md) and a [`resultType`](resulttype.md) of [`date`](checkingtype/date.md).

## See Also

### Text Checking Results for Dates and Times

- [`dateCheckingResult(range:date:)`](datecheckingresult(range_date_)~cae3ae.md) — Creates and returns a text checking result with the specified date.
- [`date`](date.md) — The date component of a type checking result.
- [`duration`](duration.md) — The duration component of a type checking result.
- [`timeZone`](timezone.md) — The time zone component of a type checking result.
