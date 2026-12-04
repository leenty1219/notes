---
title: "NSFastEnumeration"
path: /documentation/foundation/nsfastenumeration
url: https://developer.apple.com/documentation/foundation/nsfastenumeration
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSFastEnumeration

*Protocol*

A protocol that objects adopt to support fast enumeration.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol NSFastEnumeration
```

## Overview

The abstract class [`NSEnumerator`](nsenumerator.md) provides a convenience implementation that uses [`nextObject()`](nsenumerator/nextobject().md) to return items one at a time.

## Topics

### Enumeration

- [`countByEnumerating(with:objects:count:)`](nsfastenumeration/countbyenumerating(with_objects_count_)~591a8e.md) — Returns by reference a C array of objects over which the sender should iterate, and as the return value the number of objects in the array.

### Constants

- [`NSFastEnumerationState`](nsfastenumerationstate.md) — This defines the structure used as contextual information in the [`NSFastEnumeration`](nsfastenumeration.md) protocol.

## Relationships

### Conforming Types

- [`FileManager.DirectoryEnumerator`](filemanager/directoryenumerator.md) — An object that enumerates the contents of a directory.
- [`NSArray`](nsarray.md) — A static ordered collection of objects.
- [`NSCountedSet`](nscountedset.md) — A mutable, unordered collection of distinct objects that may appear more than once in the collection.
- [`NSDictionary`](nsdictionary.md) — A static collection of objects associated with unique keys.
- [`NSEnumerator`](nsenumerator.md) — An abstract class whose subclasses enumerate collections of objects, such as arrays and dictionaries.
- [`NSHashTable`](nshashtable.md) — A collection similar to a set, but with broader range of available memory semantics.
- [`NSMapTable`](nsmaptable.md) — A collection similar to a dictionary, but with a broader range of available memory semantics.
- [`NSMutableArray`](nsmutablearray.md) — A dynamic ordered collection of objects.
- [`NSMutableDictionary`](nsmutabledictionary.md) — A dynamic collection of objects associated with unique keys.
- [`NSMutableOrderedSet`](nsmutableorderedset.md) — A dynamic, ordered collection of unique objects.
- [`NSMutableSet`](nsmutableset.md) — A dynamic unordered collection of unique objects.
- [`NSOrderedCollectionDifference`](nsorderedcollectiondifference.md) — An object representing the difference between two ordered collections.
- [`NSOrderedSet`](nsorderedset.md) — A static, ordered collection of unique objects.
- [`NSPointerArray`](nspointerarray.md) — A collection similar to an array, but with a broader range of available memory semantics.
- [`NSSet`](nsset.md) — A static, unordered collection of unique objects.

## See Also

### Iteration

- [`NSEnumerator`](nsenumerator.md) — An abstract class whose subclasses enumerate collections of objects, such as arrays and dictionaries.
- [`NSFastEnumerationIterator`](nsfastenumerationiterator.md)
- [`NSIndexSetIterator`](nsindexsetiterator.md) — An iterator suitable for enumerating the elements of an index set.
- [`NSEnumerationOptions`](nsenumerationoptions.md) — Options for block enumeration operations.
- [`NSSortOptions`](nssortoptions.md) — Options for block sorting operations.
