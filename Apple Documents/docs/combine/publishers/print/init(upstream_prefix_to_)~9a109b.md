---
title: "init(upstream:prefix:to:)"
path: /documentation/combine/publishers/print/init(upstream:prefix:to:)
url: https://developer.apple.com/documentation/combine/publishers/print/init(upstream:prefix:to:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:prefix:to:)

*Initializer*

Creates a publisher that prints log messages for all publishing events.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, prefix: String, to stream: (any TextOutputStream)? = nil)
```

## Parameters

- `upstream`: The publisher from which this publisher receives elements.
- `prefix`: A string with which to prefix all log messages.
