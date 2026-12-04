---
title: "init(start:duration:)"
path: /documentation/foundation/nsdateinterval/init(start:duration:)
url: https://developer.apple.com/documentation/foundation/nsdateinterval/init(start:duration:)
kind: init
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(start:duration:)

*Initializer*

Initializes a date interval with a given start date and duration.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
init(start startDate: Date, duration: TimeInterval)
```

## Parameters

- `startDate`: The start date of the date interval.
- `duration`: The duration from the start date for the date interval.

  > **Important**
>
>  This method raises an `NSArgumentException` if [`duration`](duration.md) is less than `0`.

## Discussion

This is the designated initializer.

## See Also

### Creating Date Intervals

- [`init()`](init().md) — Initializes a date interval by setting the start and end date to the current date.
- [`init(start:end:)`](init(start_end_)~b3fe15.md) — Initializes a date interval from a given start date and end date.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Returns a date interval initialized from data in the given unarchiver.
