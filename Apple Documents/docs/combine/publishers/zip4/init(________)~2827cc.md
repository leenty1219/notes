---
title: "init(_:_:_:_:)"
path: /documentation/combine/publishers/zip4/init(_:_:_:_:)
url: https://developer.apple.com/documentation/combine/publishers/zip4/init(_:_:_:_:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(_:_:_:_:)

*Initializer*

Creates a publisher created by applying the zip function to four upstream publishers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(_ a: A, _ b: B, _ c: C, _ d: D)
```

## Parameters

- `a`: A publisher to zip.
- `b`: A second publisher to zip.
- `c`: A third publisher to zip.
- `d`: A fourth publisher to zip.
