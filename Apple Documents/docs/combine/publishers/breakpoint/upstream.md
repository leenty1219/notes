---
title: "upstream"
path: /documentation/combine/publishers/breakpoint/upstream
url: https://developer.apple.com/documentation/combine/publishers/breakpoint/upstream
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# upstream

*Instance Property*

The publisher from which this publisher receives elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let upstream: Upstream
```

## See Also

### Inspecting publisher properties

- [`receiveSubscription`](receivesubscription.md) — A closure that executes when the publisher receives a subscription, and can raise a debugger signal by returning a true Boolean value.
- [`receiveOutput`](receiveoutput.md) — A closure that executes when the publisher receives output from the upstream publisher, and can raise a debugger signal by returning a true Boolean value.
- [`receiveCompletion`](receivecompletion.md) — A closure that executes when the publisher receives completion, and can raise a debugger signal by returning a true Boolean value.
