---
title: "nanoseconds(_:)"
path: /documentation/combine/immediatescheduler/schedulertimetype/stride/nanoseconds(_:)
url: https://developer.apple.com/documentation/combine/immediatescheduler/schedulertimetype/stride/nanoseconds(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# nanoseconds(_:)

*Type Method*

Converts the specified number of nanoseconds into an instance of this scheduler time type.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func nanoseconds(_ ns: Int) -> ImmediateScheduler.SchedulerTimeType.Stride
```

## See Also

### Creating Scheduler Time Strides from Seconds

- [`microseconds(_:)`](microseconds(__)~59fae7.md) — Converts the specified number of microseconds into an instance of this scheduler time type.
- [`milliseconds(_:)`](milliseconds(__)~16f23a.md) — Converts the specified number of milliseconds into an instance of this scheduler time type.
- [`seconds(_:)`](seconds(__)-8lm65~4a0b61.md) — Converts the specified number of seconds, as a floating-point value, into an instance of this scheduler time type.
- [`seconds(_:)`](seconds(__)-9uwki~dd51c4.md) — Converts the specified number of seconds into an instance of this scheduler time type.
