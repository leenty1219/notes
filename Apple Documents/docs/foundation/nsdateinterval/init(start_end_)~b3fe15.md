---
title: "init(start:end:)"
path: /documentation/foundation/nsdateinterval/init(start:end:)
url: https://developer.apple.com/documentation/foundation/nsdateinterval/init(start:end:)
kind: init
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(start:end:)

*Initializer*

Initializes a date interval from a given start date and end date.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
convenience init(start startDate: Date, end endDate: Date)
```

## Parameters

- `startDate`: The start date of the date interval.
- `endDate`: The end date of the date interval.

  > **Important**
>
>  This method raises an `NSArgumentException` if [`endDate`](enddate.md) occurs earlier than [`startDate`](startdate.md).

## See Also

### Creating Date Intervals

- [`init()`](init().md) — Initializes a date interval by setting the start and end date to the current date.
- [`init(start:duration:)`](init(start_duration_)~eb1e13.md) — Initializes a date interval with a given start date and duration.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Returns a date interval initialized from data in the given unarchiver.
