---
title: "predicate"
path: /documentation/combine/publishers/tryfirstwhere/predicate
url: https://developer.apple.com/documentation/combine/publishers/tryfirstwhere/predicate
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# predicate

*Instance Property*

The error-throwing closure that determines whether to publish an element.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let predicate: (Publishers.TryFirstWhere<Upstream>.Output) throws -> Bool
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
