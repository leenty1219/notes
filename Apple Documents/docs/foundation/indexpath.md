---
title: "IndexPath"
path: /documentation/foundation/indexpath
url: https://developer.apple.com/documentation/foundation/indexpath
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# IndexPath

*Structure*

A list of indexes that together represent the path to a specific location in a tree of nested arrays.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct IndexPath
```

## Overview

Each index in an index path represents the index into an array of children from one node in the tree to another, deeper, node.

## Topics

### Creating Index Paths

- [`init()`](indexpath/init().md) — Creates an empty index path.
- [`init(index:)`](indexpath/init(index_)~acb784.md) — Creates an index path with a single element.
- [`init(arrayLiteral:)`](indexpath/init(arrayliteral_)~b77b41.md) — Creates an index path from an array literal.
- [`init(indexes:)`](indexpath/init(indexes_)-7auqk~6e9442.md) — Creates an index path from an array of elements.
- [`init(indexes:)`](indexpath/init(indexes_)-55we8~af95a0.md) — Creates an index path from a sequence of integers.
- [`IndexPath.Element`](indexpath/element.md) — A type that represents one node of an index path.

### Working with Special Node Names

- [`endIndex`](indexpath/endindex.md) — One past the index of the last node in the index path.
- [`item`](indexpath/item-8cp0y.md) — The value of the item element of the index path.
- [`row`](indexpath/row.md) — The value of the row element of the index path.
- [`section`](indexpath/section-8h7wo.md) — The value of the section element of the index path.
- [`startIndex`](indexpath/startindex.md) — The index of the first node in the index path.

### Accessing Nodes

- [`subscript(_:)`](indexpath/subscript(__)-6p6ul~ec5b11.md) — Accesses one of the index path’s nodes.
- [`subscript(_:)`](indexpath/subscript(__)-4pgu1~c5565e.md) — Accesses a contiguous subrange of the index path’s nodes.

### Adding Nodes

- [`+(_:_:)`](indexpath/+(____)~18b903.md) — Combines the elements of two index paths into a single index path.
- [`+=(_:_:)`](indexpath/+=(____)~89f1d4.md) — Appends the elements of another index path to this index path.

### Selecting Nodes

- [`append(_:)`](indexpath/append(__)-6dxrh~5ff827.md) — Appends the nodes of another index path to this one.
- [`append(_:)`](indexpath/append(__)-6vsd5~1cbf09.md) — Appends an array of elements to this index path as additional nodes.
- [`append(_:)`](indexpath/append(__)-7qv6f~5a4ff7.md) — Appends a single element to this index path as a new node.
- [`appending(_:)`](indexpath/appending(__)-93eco~d81926.md) — Returns a new index path containing the elements of this one plus the given element.
- [`appending(_:)`](indexpath/appending(__)-53tcl~50dc76.md) — Returns a new index path containing the elements of this one plus those of another index path.
- [`appending(_:)`](indexpath/appending(__)-174v0~a43dfc.md) — Returns a new index path containing the elements of this one plus an array of additional elements.
- [`compare(_:)`](indexpath/compare(__)~fdc881.md) — Compares this index path to another in depth-first traversal order.
- [`dropLast()`](indexpath/droplast().md) — Return a new index path containing all but the last element.
- [`index(after:)`](indexpath/index(after_)~976478.md) — Returns the index that follows the given index.
- [`index(before:)`](indexpath/index(before_)~ee7e99.md) — Returns the index that precedes the given index.
- [`makeIterator()`](indexpath/makeiterator().md) — Returns an iterator over the nodes of the index path.

### Excluding Nodes

- [`dropLast()`](indexpath/droplast().md) — Return a new index path containing all but the last element.

### Iterating over Nodes

- [`makeIterator()`](indexpath/makeiterator().md) — Returns an iterator over the nodes of the index path.

### Comparing Index Paths

- [`compare(_:)`](indexpath/compare(__)~fdc881.md) — Compares this index path to another in depth-first traversal order.

### Manipulating Indexes

- [`IndexPath.Index`](indexpath/index.md) — A type that points to a particular node in an index path, similar to an array index.
- [`startIndex`](indexpath/startindex.md) — The index of the first node in the index path.
- [`endIndex`](indexpath/endindex.md) — One past the index of the last node in the index path.
- [`index(after:)`](indexpath/index(after_)~976478.md) — Returns the index that follows the given index.
- [`index(before:)`](indexpath/index(before_)~ee7e99.md) — Returns the index that precedes the given index.
- [`IndexPath.Indices`](indexpath/indices.md) — A type that represents a group of nodes in an index path.

### Using Reference Types

- [`NSIndexPath`](nsindexpath.md) — A list of indexes that together represent the path to a specific location in a tree of nested arrays.

### Initializers

- [`init(item:section:)`](indexpath/init(item_section_)-359jo~0594e8.md) — Creates an index path that references an item in a particular section.
- [`init(item:section:)`](indexpath/init(item_section_)-rib~8ccad7.md) — Initialize for use with `NSCollectionView`.
- [`init(row:section:)`](indexpath/init(row_section_)~251999.md) — Creates an index path that references a row in a particular section.

### Instance Properties

- [`item`](indexpath/item-6rh8l.md) — The item of this index path, when used with `NSCollectionView`.
- [`section`](indexpath/section-2059m.md) — The section of this index path, when used with `NSCollectionView`.

## Relationships

### Conforms To

- [`BidirectionalCollection`](../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`Comparable`](../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`MutableCollection`](../swift/mutablecollection.md) — A collection that supports subscript assignment.
- [`RandomAccessCollection`](../swift/randomaccesscollection.md) — A collection that supports efficient random-access index traversal.
- [`ReferenceConvertible`](referenceconvertible.md) — A decoration applied to types that are backed by a Foundation reference type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Indexes

- [`IndexSet`](indexset.md) — A collection of unique integer values that represent the indexes of elements in another collection.
