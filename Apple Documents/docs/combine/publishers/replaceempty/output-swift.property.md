---
title: "output"
path: /documentation/combine/publishers/replaceempty/output-swift.property
url: https://developer.apple.com/documentation/combine/publishers/replaceempty/output-swift.property
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# output

*Instance Property*

The element to deliver when the upstream publisher finishes without delivering any elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let output: Publishers.ReplaceEmpty<Upstream>.Output
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
