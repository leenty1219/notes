---
title: "init(_:_:)"
path: /documentation/combine/publishers/zip/init(_:_:)
url: https://developer.apple.com/documentation/combine/publishers/zip/init(_:_:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(_:_:)

*Initializer*

Creates a publisher that applies the zip function to two upstream publishers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(_ a: A, _ b: B)
```

## Parameters

- `a`: A publisher to zip.
- `b`: Another publisher to zip.
