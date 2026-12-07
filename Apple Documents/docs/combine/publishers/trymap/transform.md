---
title: "transform"
path: /documentation/combine/publishers/trymap/transform
url: https://developer.apple.com/documentation/combine/publishers/trymap/transform
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# transform

*Instance Property*

The error-throwing closure that transforms elements from the upstream publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let transform: (Upstream.Output) throws -> Output
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
