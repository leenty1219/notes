---
title: "init(upstream:predicate:)"
path: /documentation/combine/publishers/tryallsatisfy/init(upstream:predicate:)
url: https://developer.apple.com/documentation/combine/publishers/tryallsatisfy/init(upstream:predicate:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:predicate:)

*Initializer*

Returns a publisher that publishes a single Boolean value that indicates whether all received elements pass a given error-throwing predicate.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, predicate: @escaping (Upstream.Output) throws -> Bool)
```

## Parameters

- `upstream`: The publisher from which this publisher receives elements.
- `predicate`: A closure that evaluates each received element.
