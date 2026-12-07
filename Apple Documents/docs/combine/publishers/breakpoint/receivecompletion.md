---
title: "receiveCompletion"
path: /documentation/combine/publishers/breakpoint/receivecompletion
url: https://developer.apple.com/documentation/combine/publishers/breakpoint/receivecompletion
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# receiveCompletion

*Instance Property*

A closure that executes when the publisher receives completion, and can raise a debugger signal by returning a true Boolean value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let receiveCompletion: ((Subscribers.Completion<Publishers.Breakpoint<Upstream>.Failure>) -> Bool)?
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
- [`receiveSubscription`](receivesubscription.md) — A closure that executes when the publisher receives a subscription, and can raise a debugger signal by returning a true Boolean value.
- [`receiveOutput`](receiveoutput.md) — A closure that executes when the publisher receives output from the upstream publisher, and can raise a debugger signal by returning a true Boolean value.
