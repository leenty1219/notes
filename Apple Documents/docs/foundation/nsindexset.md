---
title: "NSIndexSet"
path: /documentation/foundation/nsindexset
url: https://developer.apple.com/documentation/foundation/nsindexset
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSIndexSet

*Class*

An immutable collection of unique integer values that represent indexes in another collection.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSIndexSet
```

## Overview

In Swift, this type bridges to [`IndexSet`](indexset.md); use [`NSIndexSet`](nsindexset.md) when you need reference semantics or other Foundation-specific behavior.

The `NSIndexSet` class represents an immutable collection of unique unsigned integers, known as **indexes** because of the way they are used. This collection is referred to as an **index set**. Indexes must be in the range `0 .. NSNotFound - 1`.

You use index sets in your code to store indexes into some other data structure. For example, given an `NSArray` object, you could use an index set to identify a subset of objects in that array.

You should not use index sets to store an arbitrary collection of integer values because index sets store indexes as sorted ranges. This makes them more efficient than storing a collection of individual integers. It also means that each index value can only appear once in the index set.

The designated initializers of the `NSIndexSet` class are: [`init(index:)`](nsindexset/init(index_)~acb784.md), [`init(indexesIn:)`](nsindexset/init(indexesin_)~ff6511.md), and [`init(indexSet:)`](nsindexset/init(indexset_)~97a5f3.md).

You must not subclass the `NSIndexSet` class.

The mutable subclass of `NSIndexSet` is [`NSMutableIndexSet`](nsmutableindexset.md).

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`IndexSet`](indexset.md) structure, which bridges to the [`NSIndexSet`](nsindexset.md) class and its mutable subclass, [`NSMutableIndexSet`](nsmutableindexset.md). For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

## Topics

### Creating Index Sets

- [`init(index:)`](nsindexset/init(index_)~acb784.md) — Initializes an allocated [`NSIndexSet`](nsindexset.md) object with an index.
- [`init(indexesIn:)`](nsindexset/init(indexesin_)~ff6511.md) — Initializes an allocated [`NSIndexSet`](nsindexset.md) object with an index range.
- [`init(indexSet:)`](nsindexset/init(indexset_)~97a5f3.md) — Initializes an allocated [`NSIndexSet`](nsindexset.md) object with an index set.

### Querying Index Sets

- [`contains(_:)`](nsindexset/contains(__)-bb19~e63906.md) — Indicates whether the index set contains a specific index.
- [`contains(_:)`](nsindexset/contains(__)-5j2kh~58a051.md) — Indicates whether the receiving index set contains a superset of the indexes in another index set.
- [`contains(in:)`](nsindexset/contains(in_)~c7ebe2.md) — Indicates whether the index set contains the indexes represented by an index range.
- [`intersects(in:)`](nsindexset/intersects(in_)~3f8570.md) — Indicates whether the index set contains any of the indexes in a range.
- [`count`](nsindexset/count.md) — The number of indexes in the index set.
- [`countOfIndexes(in:)`](nsindexset/countofindexes(in_)~dfac34.md) — Returns the number of indexes in the index set that are members of a given range.
- [`index(passingTest:)`](nsindexset/index(passingtest_)~9705a3.md) — Returns the index of the first object that passes the predicate Block test.
- [`indexes(passingTest:)`](nsindexset/indexes(passingtest_)~53911d.md) — Returns an `NSIndexSet` containing the receiving index set’s objects that pass the Block test.
- [`index(options:passingTest:)`](nsindexset/index(options_passingtest_)~d77332.md) — Returns the index of the first object that passes the predicate Block test using the specified enumeration options.
- [`indexes(options:passingTest:)`](nsindexset/indexes(options_passingtest_)~1ad5eb.md) — Returns an `NSIndexSet` containing the receiving index set’s objects that pass the Block test using the specified enumeration options.
- [`index(in:options:passingTest:)`](nsindexset/index(in_options_passingtest_)~c1a8f4.md) — Returns the index of the first object in the specified range that passes the predicate Block test.
- [`indexes(in:options:passingTest:)`](nsindexset/indexes(in_options_passingtest_)~0ec558.md) — Returns an `NSIndexSet` containing the receiving index set’s objects in the specified range that pass the Block test.

### Enumerating Index Set Content

- [`enumerateRanges(in:options:using:)`](nsindexset/enumerateranges(in_options_using_)~7a59ea.md) — Enumerates over the ranges in the range of objects using the block
- [`enumerateRanges(_:)`](nsindexset/enumerateranges(__)~c07956.md) — Executes a given block using each object in the index set, in the specified ranges.
- [`enumerateRanges(options:using:)`](nsindexset/enumerateranges(options_using_)~1fdbde.md) — Executes a given block using each object in the index set, in the specified ranges.

### Comparing Index Sets

- [`isEqual(to:)`](nsindexset/isequal(to_)~36f94a.md) — Indicates whether the indexes in the receiving index set are the same indexes contained in another index set.

### Getting Indexes

- [`firstIndex`](nsindexset/firstindex.md) — The first index in the index set.
- [`lastIndex`](nsindexset/lastindex.md) — The last index in the index set.
- [`indexLessThanIndex(_:)`](nsindexset/indexlessthanindex(__)~f1578f.md) — Returns either the closest index in the index set that is less than a specific index or the not-found indicator.
- [`indexLessThanOrEqual(to:)`](nsindexset/indexlessthanorequal(to_)~3390b8.md) — Returns either the closest index in the index set that is less than or equal to a specific index or the not-found indicator.
- [`indexGreaterThanOrEqual(to:)`](nsindexset/indexgreaterthanorequal(to_)~a861af.md) — Returns either the closest index in the index set that is greater than or equal to a specific index or the not-found indicator.
- [`indexGreaterThanIndex(_:)`](nsindexset/indexgreaterthanindex(__)~6391a6.md) — Returns either the closest index in the index set that is greater than a specific index or the not-found indicator.
- [`getIndexes(_:maxCount:inIndexRange:)`](nsindexset/getindexes(__maxcount_inindexrange_)~075cf3.md) — The index set fills an index buffer with the indexes contained both in the index set and in an index range, returning the number of indexes copied.

### Enumerating Indexes

- [`enumerate(_:)`](nsindexset/enumerate(__)~33a5bf.md) — Executes a given Block using each object in the index set.
- [`enumerate(options:using:)`](nsindexset/enumerate(options_using_)~f0fbd6.md) — Executes a given Block over the index set’s indexes, using the specified enumeration options.
- [`enumerate(in:options:using:)`](nsindexset/enumerate(in_options_using_)~2d816b.md) — Executes a given Block using the indexes in the specified range, using the specified enumeration options.
- [`makeIterator()`](nsindexset/makeiterator().md) — Returns an *iterator* over the elements of this *sequence*.
- [`NSIndexSetIterator`](nsindexsetiterator.md) — An iterator suitable for enumerating the elements of an index set.

### Initializers

- [`init(coder:)`](nsindexset/init(coder_)~4dd5ba.md)
- [`init(indexesInRange:)`](nsindexset/init(indexesinrange_)-67dvw~0d056c.md)
- [`init(indexesInRange:)`](nsindexset/init(indexesinrange_)-n2eh~6e98ac.md)

### Default Implementations

- [Sequence Implementations](nsindexset/sequence-implementations.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSMutableIndexSet`](nsmutableindexset.md) — A mutable collection of unique integer values that represent indexes in another collection.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
