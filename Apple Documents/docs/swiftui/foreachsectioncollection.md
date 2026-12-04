---
title: "ForEachSectionCollection"
path: /documentation/swiftui/foreachsectioncollection
url: https://developer.apple.com/documentation/swiftui/foreachsectioncollection
kind: struct
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# ForEachSectionCollection

*Structure*

A collection which allows a view to be treated as a collection of its sections in a for each loop.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct ForEachSectionCollection<Content> where Content : View
```

## Overview

You don’t use this type directly. Instead SwiftUI creates this type on your behalf.

## Relationships

### Conforms To

- [`BidirectionalCollection`](../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`RandomAccessCollection`](../swift/randomaccesscollection.md) — A collection that supports efficient random-access index traversal.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Iterating over dynamic data

- [`ForEach`](foreach.md) — A structure that computes views on demand from an underlying collection of identified data.
- [`ForEachSubviewCollection`](foreachsubviewcollection.md) — A collection which allows a view to be treated as a collection of its subviews in a for each loop.
- [`DynamicViewContent`](dynamicviewcontent.md) — A type of view that generates views from an underlying collection of data.
