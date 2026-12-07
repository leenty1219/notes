---
title: "subscribe(_:)"
path: /documentation/combine/publisher/subscribe(_:)-4u8kn
url: https://developer.apple.com/documentation/combine/publisher/subscribe(_:)-4u8kn
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# subscribe(_:)

*Instance Method*

Attaches the specified subscriber to this publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func subscribe<S>(_ subscriber: S) where S : Subscriber, Self.Failure == S.Failure, Self.Output == S.Input
```

## Parameters

- `subscriber`: The subscriber to attach to this publisher. After attaching, the subscriber can start to receive values.

## Discussion

Always call this function instead of [`receive(subscriber:)`](receive(subscriber_)~b67f69.md). Adopters of [`Publisher`](../publisher.md) must implement [`receive(subscriber:)`](receive(subscriber_)~b67f69.md). The implementation of [`subscribe(_:)`](subscribe(__)-4u8kn~5b0d5c.md) provided by [`Publisher`](../publisher.md) calls through to [`receive(subscriber:)`](receive(subscriber_)~b67f69.md).

## See Also

### Working with subscribers

- [`receive(subscriber:)`](receive(subscriber_)~b67f69.md) — Attaches the specified subscriber to this publisher.
- [`subscribe(_:)`](subscribe(__)-3fk20~2ebec8.md) — Attaches the specified subject to this publisher.
