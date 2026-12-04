---
title: "getIndexes(_:range:)"
path: /documentation/foundation/nsindexpath/getindexes(_:range:)
url: https://developer.apple.com/documentation/foundation/nsindexpath/getindexes(_:range:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getIndexes(_:range:)

*Instance Method*

Copies the indexes stored in the index path from the positions specified by the position range into the specified indexes.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getIndexes(_ indexes: UnsafeMutablePointer<Int>, range positionRange: NSRange)
```

## Parameters

- `indexes`: Pointer to a C array of at least as many [`NSUInteger`](../../objectivec/nsuinteger.md) objects as specified by the length of `positionRange`. On return, the array holds the index path’s indexes.
- `positionRange`: A range of valid positions within the index path. If the location plus the length of `positionRange` is greater than the length of the index path, this method raises an [`rangeException`](../nsexceptionname/rangeexception.md).

## Discussion

You must allocate the memory for the C array.

## See Also

### Working with Indexes

- [`index(atPosition:)`](index(atposition_)~462988.md) — Provides the value at a particular node in the index path.
- [`getIndexes(_:)`](getindexes(__)~75f32c.md) — Copies the objects contained in the index path into indexes. *(deprecated)*
