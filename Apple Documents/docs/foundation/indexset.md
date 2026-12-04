---
title: "IndexSet"
path: /documentation/foundation/indexset
url: https://developer.apple.com/documentation/foundation/indexset
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# IndexSet

*Structure*

A collection of unique integer values that represent the indexes of elements in another collection.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct IndexSet
```

## Overview

The range of valid integer values is `0...Int.max-1`. Anything outside this range is an error.

## Topics

### Creating an Index Set

- [`init()`](indexset/init().md) — Initializes an empty index set.
- [`init(integer:)`](indexset/init(integer_)~708c46.md) — Initializes an index set with a single integer.
- [`init(integersIn:)`](indexset/init(integersin_)-40cz3~0c0ea0.md) — Initializes an index set with a range of integers.

### Counting Items in a Set

- [`count(in:)`](indexset/count(in_)-v622~919ae4.md) — Returns the count of integers in `self` that intersect `range`.

### Accessing Elements

- [`subscript(_:)`](indexset/subscript(__)~a99b68.md) — Accesses one element in the index set.

### Combining Index Sets

- [`formIntersection(_:)`](indexset/formintersection(__)~55c8a2.md) — Intersects the `IndexSet` with `other`.
- [`formSymmetricDifference(_:)`](indexset/formsymmetricdifference(__)~30d3a2.md) — Exclusive or the `IndexSet` with `other`.
- [`formUnion(_:)`](indexset/formunion(__)~9e2b1c.md) — Union the `IndexSet` with `other`.
- [`intersection(_:)`](indexset/intersection(__)~702b8e.md) — Intersects the `IndexSet` with `other`.
- [`symmetricDifference(_:)`](indexset/symmetricdifference(__)~01860a.md) — Exclusive or the `IndexSet` with `other`.
- [`union(_:)`](indexset/union(__)~601923.md) — Union the `IndexSet` with `other`.

### Inserting Elements

- [`insert(_:)`](indexset/insert(__)~85d6ba.md) — Insert an integer into the `IndexSet`.
- [`insert(integersIn:)`](indexset/insert(integersin_)-28eld~0bf8de.md) — Insert a range of integers into the `IndexSet`.
- [`update(with:)`](indexset/update(with_)~33e0c7.md) — Insert an integer into the `IndexSet`.

### Removing Elements

- [`remove(_:)`](indexset/remove(__)~429b14.md) — Remove an integer from the `IndexSet`.
- [`remove(integersIn:)`](indexset/remove(integersin_)-7dhfw~45ef7d.md) — Remove a range of integers from the `IndexSet`.
- [`remove(integersIn:)`](indexset/remove(integersin_)-54370~a9420d.md) — Remove a range of integers from the `IndexSet`.
- [`removeAll()`](indexset/removeall().md) — Remove all values from the `IndexSet`.

### Testing Set Membership

- [`contains(_:)`](indexset/contains(__)~6f3567.md) — Returns `true` if `self` contains `integer`.
- [`contains(integersIn:)`](indexset/contains(integersin_)-9frtv~c39212.md) — Returns `true` if `self` contains all of the integers in `indexSet`.
- [`contains(integersIn:)`](indexset/contains(integersin_)-sma8~15fb03.md) — Returns `true` if `self` contains all of the integers in `range`.
- [`intersects(integersIn:)`](indexset/intersects(integersin_)-3sdmv~402eaf.md) — Returns `true` if `self` intersects any of the integers in `range`.

### Manipulating Indexes

- [`startIndex`](indexset/startindex.md) — The beginning index in the set.
- [`endIndex`](indexset/endindex.md) — The ending index in the set.
- [`index(after:)`](indexset/index(after_)~976478.md) — Returns the index that follows the given index in the set.
- [`index(before:)`](indexset/index(before_)~ee7e99.md) — Returns the index that precedes the given index in the set.
- [`formIndex(after:)`](indexset/formindex(after_)~f2b9c5.md) — Modifies the given index to refer to the item after the one it currently refers to.
- [`formIndex(before:)`](indexset/formindex(before_)~8ea264.md) — Modifies the given index to refer to the item before the one it currently refers to.
- [`indexRange(in:)`](indexset/indexrange(in_)-539lz~c3b1f2.md) — Return a `Range<IndexSet.Index>` which can be used to subscript the index set.

### Finding Elements

- [`integerLessThanOrEqualTo(_:)`](indexset/integerlessthanorequalto(__)~54acf2.md) — Returns an integer contained in `self` which is less than or equal to `integer`, or `nil` if a result could not be found.
- [`integerGreaterThan(_:)`](indexset/integergreaterthan(__)~431db7.md) — Returns an integer contained in `self` which is greater than `integer`, or `nil` if a result could not be found.
- [`integerGreaterThanOrEqualTo(_:)`](indexset/integergreaterthanorequalto(__)~6e24ee.md) — Returns an integer contained in `self` which is greater than or equal to `integer`, or `nil` if a result could not be found.
- [`integerLessThan(_:)`](indexset/integerlessthan(__)~aa7ae3.md) — Returns an integer contained in `self` which is less than `integer`, or `nil` if a result could not be found.

### Selecting Elements

- [`filteredIndexSet(in:includeInteger:)`](indexset/filteredindexset(in_includeinteger_)-6cdvc~ed5aef.md) — Returns an IndexSet filtered according to the result of `includeInteger`.
- [`filteredIndexSet(in:includeInteger:)`](indexset/filteredindexset(in_includeinteger_)-9dn86~d6d607.md) — Returns an IndexSet filtered according to the result of `includeInteger`.
- [`filteredIndexSet(includeInteger:)`](indexset/filteredindexset(includeinteger_)~603ce9.md) — Returns an IndexSet filtered according to the result of `includeInteger`.

### Iterating Over Elements

- [`makeIterator()`](indexset/makeiterator().md) — Returns an iterator over the elements of this sequence.

### Shifting Index Groups

- [`shift(startingAt:by:)`](indexset/shift(startingat_by_)~ba3947.md) — For a positive delta, shifts the indexes in [index, INT_MAX] to the right, thereby inserting an “empty space” [index, delta], for a negative delta, shifts the indexes in [index, INT_MAX] to the left, thereby deleting the indexes in the r...

### Getting a Range-Based View

- [`rangeView(of:)`](indexset/rangeview(of_)-5xqe8~7648c1.md) — Returns a `Range`-based view of `self`.
- [`rangeView`](indexset/rangeview-swift.property.md) — Returns a `Range`-based view of the entire contents of `self`.
- [`IndexSet.RangeView`](indexset/rangeview-swift.struct.md) — A view of the contents of an IndexSet, organized by range.

### Using Reference Types

- [`NSIndexSet`](nsindexset.md) — An immutable collection of unique integer values that represent indexes in another collection.
- [`NSMutableIndexSet`](nsmutableindexset.md) — A mutable collection of unique integer values that represent indexes in another collection.

### Structures

- [`IndexSet.Index`](indexset/index.md) — The mechanism for accessing the integers stored in an IndexSet.

### Initializers

- [`init(integersIn:)`](indexset/init(integersin_)-2zs95~2ec5ec.md) — Initialize an `IndexSet` with a range of integers.
- [`init(integersIn:)`](indexset/init(integersin_)-54nqd~c1c94e.md)

### Instance Properties

- [`count`](indexset/count.md) — Returns the number of integers in `self`.
- [`first`](indexset/first.md) — The first integer in `self`, or nil if `self` is empty.
- [`isEmpty`](indexset/isempty.md) — Returns `true` if self contains no values.
- [`last`](indexset/last.md) — The last integer in `self`, or nil if `self` is empty.

### Instance Methods

- [`contains(integersIn:)`](indexset/contains(integersin_)-4k1o8~c066b1.md) — Returns `true` if `self` contains all of the integers in `range`.
- [`count(in:)`](indexset/count(in_)-7irji~a58b64.md) — Returns the count of integers in `self` that intersect `range`.
- [`indexRange(in:)`](indexset/indexrange(in_)-6057o~8b80c0.md) — Return a `Range<IndexSet.Index>` which can be used to subscript the index set.
- [`insert(integersIn:)`](indexset/insert(integersin_)-9wcrp~1fad53.md) — Insert a range of integers into the `IndexSet`.
- [`intersects(integersIn:)`](indexset/intersects(integersin_)-9cq7w~1363c9.md) — Returns `true` if `self` intersects any of the integers in `range`.
- [`rangeView(of:)`](indexset/rangeview(of_)-4jdy1~07b5e6.md) — Returns a `Range`-based view of `self`.

### Type Aliases

- [`IndexSet.Element`](indexset/element.md) — An alias for the type that an index set holds.

## Relationships

### Conforms To

- [`BidirectionalCollection`](../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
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
- [`ReferenceConvertible`](referenceconvertible.md) — A decoration applied to types that are backed by a Foundation reference type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Indexes

- [`IndexPath`](indexpath.md) — A list of indexes that together represent the path to a specific location in a tree of nested arrays.
