---
title: "init(start:duration:)"
path: /documentation/foundation/dateinterval/init(start:duration:)
url: https://developer.apple.com/documentation/foundation/dateinterval/init(start:duration:)
kind: init
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(start:duration:)

*Initializer*

Initializes an interval with the specified start date and duration.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
init(start: Date, duration: TimeInterval)
```

## Discussion

Precondition: `duration >= 0`

## See Also

### Creating a Date Interval

- [`init()`](init().md) — Initializes an interval with start and end dates set to the current date and the duration set to `0`.
- [`init(start:end:)`](init(start_end_)~b3fe15.md) — Initializes an interval with the specified start and end date.
