---
title: "receive(subscriber:)"
path: /documentation/combine/publisher/receive(subscriber:)
url: https://developer.apple.com/documentation/combine/publisher/receive(subscriber:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# receive(subscriber:)

*Instance Method*

Attaches the specified subscriber to this publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func receive<S>(subscriber: S) where S : Subscriber, Self.Failure == S.Failure, Self.Output == S.Input
```

## Parameters

- `subscriber`: The subscriber to attach to this [`Publisher`](../publisher.md), after which it can receive values.

## Discussion

Implementations of [`Publisher`](../publisher.md) must implement this method.

The provided implementation of [`subscribe(_:)`](subscribe(__)-4u8kn~5b0d5c.md)calls this method.

## See Also

### Working with subscribers

- [`subscribe(_:)`](subscribe(__)-4u8kn~5b0d5c.md) — Attaches the specified subscriber to this publisher.
- [`subscribe(_:)`](subscribe(__)-3fk20~2ebec8.md) — Attaches the specified subject to this publisher.
