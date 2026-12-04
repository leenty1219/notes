---
title: "NSIndexSetIterator"
path: /documentation/foundation/nsindexsetiterator
url: https://developer.apple.com/documentation/foundation/nsindexsetiterator
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSIndexSetIterator

*Structure*

An iterator suitable for enumerating the elements of an index set.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct NSIndexSetIterator
```

## Overview

You typically obtain an index set iterator by calling the [`makeIterator()`](nsindexset/makeiterator().md) function of an [`NSIndexSet`](nsindexset.md) instance.

## Relationships

### Conforms To

- [`IteratorProtocol`](../swift/iteratorprotocol.md) — A type that supplies the values of a sequence one at a time.

## See Also

### Iteration

- [`NSEnumerator`](nsenumerator.md) — An abstract class whose subclasses enumerate collections of objects, such as arrays and dictionaries.
- [`NSFastEnumeration`](nsfastenumeration.md) — A protocol that objects adopt to support fast enumeration.
- [`NSFastEnumerationIterator`](nsfastenumerationiterator.md)
- [`NSEnumerationOptions`](nsenumerationoptions.md) — Options for block enumeration operations.
- [`NSSortOptions`](nssortoptions.md) — Options for block sorting operations.
