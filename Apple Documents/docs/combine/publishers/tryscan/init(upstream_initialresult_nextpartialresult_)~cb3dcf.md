---
title: "init(upstream:initialResult:nextPartialResult:)"
path: /documentation/combine/publishers/tryscan/init(upstream:initialresult:nextpartialresult:)
url: https://developer.apple.com/documentation/combine/publishers/tryscan/init(upstream:initialresult:nextpartialresult:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:initialResult:nextPartialResult:)

*Initializer*

Creates a publisher that transforms elements from the upstream publisher by providing the current element to a failable closure along with the last value returned by the closure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, initialResult: Output, nextPartialResult: @escaping (Output, Upstream.Output) throws -> Output)
```

## Parameters

- `upstream`: The publisher that this publisher receives elements from.
- `initialResult`: The previous result returned by the `nextPartialResult` closure.
- `nextPartialResult`: An error-throwing closure that takes as its arguments the previous value returned by the closure and the next element emitted from the upstream publisher.
