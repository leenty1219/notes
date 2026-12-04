---
title: "subscript(_:)"
path: /documentation/foundation/data/subscript(_:)-59z5z
url: https://developer.apple.com/documentation/foundation/data/subscript(_:)-59z5z
kind: subscript
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# subscript(_:)

*Instance Subscript*

Accesses the bytes at the specified range of indexes.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
subscript<R>(rangeExpression: R) -> Data where R : RangeExpression, R.Bound : FixedWidthInteger { get set }
```
