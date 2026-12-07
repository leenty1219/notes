---
title: "upstream"
path: /documentation/combine/publishers/throttle/upstream
url: https://developer.apple.com/documentation/combine/publishers/throttle/upstream
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# upstream

*Instance Property*

The publisher from which this publisher receives elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let upstream: Upstream
```

## See Also

### Inspecting publisher properties

- [`interval`](interval.md) — The interval in which to find and emit the most recent element.
- [`scheduler`](scheduler.md) — The scheduler on which to publish elements.
- [`latest`](latest.md) — A Boolean value indicating whether to publish the most recent element.
