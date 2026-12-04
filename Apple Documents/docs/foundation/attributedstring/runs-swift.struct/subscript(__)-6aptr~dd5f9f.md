---
title: "subscript(_:)"
path: /documentation/foundation/attributedstring/runs-swift.struct/subscript(_:)-6aptr
url: https://developer.apple.com/documentation/foundation/attributedstring/runs-swift.struct/subscript(_:)-6aptr
kind: subscript
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# subscript(_:)

*Instance Subscript*

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@preconcurrency subscript<T>(keyPath: KeyPath<AttributeDynamicLookup, T>) -> AttributedString.Runs.AttributesSlice1<T> where T : AttributedStringKey, T.Value : Sendable { get }
```
