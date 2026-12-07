---
title: "receive(_:)"
path: /documentation/combine/subscriber/receive(_:)
url: https://developer.apple.com/documentation/combine/subscriber/receive(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# receive(_:)

*Instance Method*

Tells the subscriber that the publisher has produced an element.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func receive(_ input: Self.Input) -> Subscribers.Demand
```

## Parameters

- `input`: The published element.

## Return Value

A `Subscribers.Demand` instance indicating how many more elements the subscriber expects to receive.

## Mentioned in

- [Processing Published Elements with Subscribers](../processing-published-elements-with-subscribers.md)

## See Also

### Receiving elements

- [`receive()`](receive().md) — Tells the subscriber that a publisher of void elements is ready to receive further requests.
