---
title: "subscribe(_:)"
path: /documentation/combine/publisher/subscribe(_:)-3fk20
url: https://developer.apple.com/documentation/combine/publisher/subscribe(_:)-3fk20
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# subscribe(_:)

*Instance Method*

Attaches the specified subject to this publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func subscribe<S>(_ subject: S) -> AnyCancellable where S : Subject, Self.Failure == S.Failure, Self.Output == S.Output
```

## Parameters

- `subject`: The subject to attach to this publisher.

## Mentioned in

- [Controlling Publishing with Connectable Publishers](../controlling-publishing-with-connectable-publishers.md)

## See Also

### Working with subscribers

- [`receive(subscriber:)`](receive(subscriber_)~b67f69.md) — Attaches the specified subscriber to this publisher.
- [`subscribe(_:)`](subscribe(__)-4u8kn~5b0d5c.md) — Attaches the specified subscriber to this publisher.
