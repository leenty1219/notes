---
title: "formIndex(before:)"
path: /documentation/foundation/indexset/formindex(before:)
url: https://developer.apple.com/documentation/foundation/indexset/formindex(before:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# formIndex(before:)

*Instance Method*

Modifies the given index to refer to the item before the one it currently refers to.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func formIndex(before i: inout IndexSet.Index)
```

## See Also

### Manipulating Indexes

- [`startIndex`](startindex.md) — The beginning index in the set.
- [`endIndex`](endindex.md) — The ending index in the set.
- [`index(after:)`](index(after_)~976478.md) — Returns the index that follows the given index in the set.
- [`index(before:)`](index(before_)~ee7e99.md) — Returns the index that precedes the given index in the set.
- [`formIndex(after:)`](formindex(after_)~f2b9c5.md) — Modifies the given index to refer to the item after the one it currently refers to.
- [`indexRange(in:)`](indexrange(in_)-539lz~c3b1f2.md) — Return a `Range<IndexSet.Index>` which can be used to subscript the index set.
