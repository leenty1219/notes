---
title: "receiveCompletion"
path: /documentation/combine/publishers/handleevents/receivecompletion
url: https://developer.apple.com/documentation/combine/publishers/handleevents/receivecompletion
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# receiveCompletion

*Instance Property*

A closure that executes when the upstream publisher finishes normally or terminates with an error.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var receiveCompletion: ((Subscribers.Completion<Publishers.HandleEvents<Upstream>.Failure>) -> Void)?
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
- [`receiveSubscription`](receivesubscription.md) — A closure that executes when the publisher receives the subscription from the upstream publisher.
- [`receiveOutput`](receiveoutput.md) — A closure that executes when the publisher receives a value from the upstream publisher.
- [`receiveCancel`](receivecancel.md) — A closure that executes when the downstream receiver cancels publishing.
- [`receiveRequest`](receiverequest.md) — A closure that executes when the publisher receives a request for more elements.
