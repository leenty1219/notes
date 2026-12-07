---
title: "customError"
path: /documentation/combine/publishers/timeout/customerror
url: https://developer.apple.com/documentation/combine/publishers/timeout/customerror
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# customError

*Instance Property*

A closure that executes if the publisher times out. The publisher sends the failure returned by this closure to the subscriber as the reason for termination.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let customError: (() -> Publishers.Timeout<Upstream, Context>.Failure)?
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
- [`interval`](interval.md) — The maximum time interval the publisher can go without emitting an element, expressed in the time system of the scheduler.
- [`scheduler`](scheduler.md) — The scheduler on which to deliver events.
- [`options`](options.md) — Scheduler options that customize the delivery of elements.
