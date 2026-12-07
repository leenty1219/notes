---
title: "init(start:end:)"
path: /documentation/foundation/dateinterval/init(start:end:)
url: https://developer.apple.com/documentation/foundation/dateinterval/init(start:end:)
kind: init
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(start:end:)

*Initializer*

Initializes an interval with the specified start and end date.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
init(start: Date, end: Date)
```

## Discussion

Precondition: `end >= start`

## See Also

### Creating a Date Interval

- [`init()`](init().md) — Initializes an interval with start and end dates set to the current date and the duration set to `0`.
- [`init(start:duration:)`](init(start_duration_)~eb1e13.md) — Initializes an interval with the specified start date and duration.
