---
title: "upstream"
path: /documentation/combine/publishers/delay/upstream
url: https://developer.apple.com/documentation/combine/publishers/delay/upstream
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# upstream

*Instance Property*

The publisher from which this publisher receives its elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let upstream: Upstream
```

## See Also

### Inspecting publisher properties

- [`interval`](interval.md) — The amount of time to delay.
- [`tolerance`](tolerance.md) — The allowed tolerance in firing delayed events.
- [`scheduler`](scheduler.md) — The scheduler to deliver the delayed events.
- [`options`](options.md) — Options relevant to the scheduler’s behavior.
