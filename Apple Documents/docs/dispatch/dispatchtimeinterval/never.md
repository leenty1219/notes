---
title: "DispatchTimeInterval.never"
path: /documentation/dispatch/dispatchtimeinterval/never
url: https://developer.apple.com/documentation/dispatch/dispatchtimeinterval/never
kind: case
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchTimeInterval.never

*Case*

No interval.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case never
```

## Discussion

Use this case to specify a time interval that never occurs. For example, specify this value for a timer’s repeat interval to prevent a timer from repeating.

## See Also

### Enumeration Cases

- [`DispatchTimeInterval.seconds(_:)`](seconds(__)~4f38ee.md) — A number of seconds.
- [`DispatchTimeInterval.milliseconds(_:)`](milliseconds(__)~16f23a.md) — A number of milliseconds.
- [`DispatchTimeInterval.microseconds(_:)`](microseconds(__)~59fae7.md) — A number of microseconds.
- [`DispatchTimeInterval.nanoseconds(_:)`](nanoseconds(__)~8390c0.md) — A number of nanoseconds.
