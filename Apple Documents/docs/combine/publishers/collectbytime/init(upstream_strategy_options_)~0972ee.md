---
title: "init(upstream:strategy:options:)"
path: /documentation/combine/publishers/collectbytime/init(upstream:strategy:options:)
url: https://developer.apple.com/documentation/combine/publishers/collectbytime/init(upstream:strategy:options:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:strategy:options:)

*Initializer*

Creates a publisher that buffers and periodically publishes its items.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, strategy: Publishers.TimeGroupingStrategy<Context>, options: Context.SchedulerOptions?)
```

## Parameters

- `upstream`: The publisher that this publisher receives elements from.
- `strategy`: The strategy with which to collect and publish elements.
- `options`: `Scheduler` options to use for the strategy.
