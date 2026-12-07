---
title: "init(indexes:)"
path: /documentation/foundation/indexpath/init(indexes:)-55we8
url: https://developer.apple.com/documentation/foundation/indexpath/init(indexes:)-55we8
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(indexes:)

*Initializer*

Creates an index path from a sequence of integers.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init<ElementSequence>(indexes: ElementSequence) where ElementSequence : Sequence, ElementSequence.Element == Int
```

## See Also

### Creating Index Paths

- [`init()`](init().md) — Creates an empty index path.
- [`init(index:)`](init(index_)~acb784.md) — Creates an index path with a single element.
- [`init(arrayLiteral:)`](init(arrayliteral_)~b77b41.md) — Creates an index path from an array literal.
- [`init(indexes:)`](init(indexes_)-7auqk~6e9442.md) — Creates an index path from an array of elements.
- [`IndexPath.Element`](element.md) — A type that represents one node of an index path.
