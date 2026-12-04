---
title: "init(upstream:output:)"
path: /documentation/combine/publishers/replaceempty/init(upstream:output:)
url: https://developer.apple.com/documentation/combine/publishers/replaceempty/init(upstream:output:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:output:)

*Initializer*

Creates a publisher that replaces an empty stream with a provided element.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, output: Publishers.ReplaceEmpty<Upstream>.Output)
```

## Parameters

- `upstream`: The element to deliver when the upstream publisher finishes without delivering any elements.
- `output`: The publisher from which this publisher receives elements.
