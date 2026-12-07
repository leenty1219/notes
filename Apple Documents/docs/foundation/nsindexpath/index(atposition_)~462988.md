---
title: "index(atPosition:)"
path: /documentation/foundation/nsindexpath/index(atposition:)
url: https://developer.apple.com/documentation/foundation/nsindexpath/index(atposition:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# index(atPosition:)

*Instance Method*

Provides the value at a particular node in the index path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func index(atPosition position: Int) -> Int
```

## Parameters

- `position`: Index value of the desired node. Node numbering starts at zero.

## Return Value

The index value at `node` or `NSNotFound` if the node is outside the range of the index path.

## See Also

### Working with Indexes

- [`getIndexes(_:range:)`](getindexes(__range_)~82dcad.md) — Copies the indexes stored in the index path from the positions specified by the position range into the specified indexes.
- [`getIndexes(_:)`](getindexes(__)~75f32c.md) — Copies the objects contained in the index path into indexes. *(deprecated)*
