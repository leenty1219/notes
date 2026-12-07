---
title: "AttributedString.Runs.AttributesSlice5"
path: /documentation/foundation/attributedstring/runs-swift.struct/attributesslice5
url: https://developer.apple.com/documentation/foundation/attributedstring/runs-swift.struct/attributesslice5
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributedString.Runs.AttributesSlice5

*Structure*

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@preconcurrency struct AttributesSlice5<T, U, V, W, X> where T : AttributedStringKey, U : AttributedStringKey, V : AttributedStringKey, W : AttributedStringKey, X : AttributedStringKey, T.Value : Sendable, U.Value : Sendable, V.Value : Sendable, W.Value : Sendable, X.Value : Sendable
```

## Relationships

### Conforms To

- [`BidirectionalCollection`](../../../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`Collection`](../../../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../../../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
