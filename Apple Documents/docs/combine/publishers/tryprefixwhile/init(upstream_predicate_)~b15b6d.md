---
title: "init(upstream:predicate:)"
path: /documentation/combine/publishers/tryprefixwhile/init(upstream:predicate:)
url: https://developer.apple.com/documentation/combine/publishers/tryprefixwhile/init(upstream:predicate:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:predicate:)

*Initializer*

Creates a publisher that republishes elements while an error-throwing predicate closure indicates publishing should continue.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, predicate: @escaping (Publishers.TryPrefixWhile<Upstream>.Output) throws -> Bool)
```

## Parameters

- `upstream`: The publisher from which this publisher receives elements.
- `predicate`: The error-throwing closure that determines whether publishing should continue.
