---
title: "interval"
path: /documentation/combine/publishers/delay/interval
url: https://developer.apple.com/documentation/combine/publishers/delay/interval
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# interval

*Instance Property*

The amount of time to delay.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let interval: Context.SchedulerTimeType.Stride
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives its elements.
- [`tolerance`](tolerance.md) — The allowed tolerance in firing delayed events.
- [`scheduler`](scheduler.md) — The scheduler to deliver the delayed events.
- [`options`](options.md) — Options relevant to the scheduler’s behavior.
