---
title: "Publishers.ReceiveOn"
path: /documentation/combine/publishers/receiveon
url: https://developer.apple.com/documentation/combine/publishers/receiveon
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.ReceiveOn

*Structure*

A publisher that delivers elements to its downstream subscriber on a specific scheduler.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct ReceiveOn<Upstream, Context> where Upstream : Publisher, Context : Scheduler
```

## Topics

### Creating a receive-on Publisher

- [`init(upstream:scheduler:options:)`](receiveon/init(upstream_scheduler_options_)~e47956.md) — Creates a publisher that delivers elements to its downstream subscriber on a specific scheduler.

### Declaring supporting types

- [`Publishers.ReceiveOn.Output`](receiveon/output.md) — The kind of values published by this publisher.
- [`Publishers.ReceiveOn.Failure`](receiveon/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](receiveon/upstream.md) — The publisher from which this publisher receives elements.
- [`scheduler`](receiveon/scheduler.md) — The scheduler the publisher uses to deliver elements.
- [`options`](receiveon/options.md) — Scheduler options used to customize element delivery.

## Relationships

### Conforms To

- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Working with subscribers

- [`Publishers.SubscribeOn`](subscribeon.md) — A publisher that receives elements from an upstream publisher on a specific scheduler.
