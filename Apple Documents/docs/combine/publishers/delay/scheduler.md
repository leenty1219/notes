---
title: "scheduler"
path: /documentation/combine/publishers/delay/scheduler
url: https://developer.apple.com/documentation/combine/publishers/delay/scheduler
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# scheduler

*Instance Property*

The scheduler to deliver the delayed events.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let scheduler: Context
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives its elements.
- [`interval`](interval.md) — The amount of time to delay.
- [`tolerance`](tolerance.md) — The allowed tolerance in firing delayed events.
- [`options`](options.md) — Options relevant to the scheduler’s behavior.
