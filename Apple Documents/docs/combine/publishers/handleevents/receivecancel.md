---
title: "receiveCancel"
path: /documentation/combine/publishers/handleevents/receivecancel
url: https://developer.apple.com/documentation/combine/publishers/handleevents/receivecancel
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# receiveCancel

*Instance Property*

A closure that executes when the downstream receiver cancels publishing.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var receiveCancel: (() -> Void)?
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
- [`receiveSubscription`](receivesubscription.md) — A closure that executes when the publisher receives the subscription from the upstream publisher.
- [`receiveOutput`](receiveoutput.md) — A closure that executes when the publisher receives a value from the upstream publisher.
- [`receiveCompletion`](receivecompletion.md) — A closure that executes when the upstream publisher finishes normally or terminates with an error.
- [`receiveRequest`](receiverequest.md) — A closure that executes when the publisher receives a request for more elements.
