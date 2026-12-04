---
title: "makeIterator()"
path: /documentation/foundation/nsindexset/makeiterator()
url: https://developer.apple.com/documentation/foundation/nsindexset/makeiterator()
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# makeIterator()

*Instance Method*

Returns an *iterator* over the elements of this *sequence*.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func makeIterator() -> NSIndexSetIterator
```

## Discussion

Complexity: O(1).

## See Also

### Enumerating Indexes

- [`enumerate(_:)`](enumerate(__)~33a5bf.md) — Executes a given Block using each object in the index set.
- [`enumerate(options:using:)`](enumerate(options_using_)~f0fbd6.md) — Executes a given Block over the index set’s indexes, using the specified enumeration options.
- [`enumerate(in:options:using:)`](enumerate(in_options_using_)~2d816b.md) — Executes a given Block using the indexes in the specified range, using the specified enumeration options.
- [`NSIndexSetIterator`](../nsindexsetiterator.md) — An iterator suitable for enumerating the elements of an index set.
