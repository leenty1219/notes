---
title: "init(upstream:encoder:)"
path: /documentation/combine/publishers/encode/init(upstream:encoder:)
url: https://developer.apple.com/documentation/combine/publishers/encode/init(upstream:encoder:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:encoder:)

*Initializer*

Creates a publisher that decodes elements received from an upstream publisher, using a given decoder.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, encoder: Coder)
```

## Parameters

- `upstream`: The publisher from which this publisher receives elements.
- `encoder`: The encoder that decodes elements received from the upstream publisher.
