---
title: "transform"
path: /documentation/combine/publishers/maperror/transform
url: https://developer.apple.com/documentation/combine/publishers/maperror/transform
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# transform

*Instance Property*

The closure that converts the upstream failure into a new error.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let transform: (Upstream.Failure) -> Failure
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
