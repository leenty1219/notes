---
title: "init(upstream:predicate:)"
path: /documentation/combine/publishers/tryfirstwhere/init(upstream:predicate:)
url: https://developer.apple.com/documentation/combine/publishers/tryfirstwhere/init(upstream:predicate:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:predicate:)

*Initializer*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, predicate: @escaping (Publishers.TryFirstWhere<Upstream>.Output) throws -> Bool)
```
