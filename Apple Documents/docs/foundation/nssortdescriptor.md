---
title: "NSSortDescriptor"
path: /documentation/foundation/nssortdescriptor
url: https://developer.apple.com/documentation/foundation/nssortdescriptor
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSSortDescriptor

*Class*

An immutable description of how to order a collection of objects according to a property common to all the objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSSortDescriptor
```

## Overview

You construct instances of [`NSSortDescriptor`](nssortdescriptor.md) by specifying the key path of the property to compare and the order of the sort (ascending or descending). Optionally, you can also specify a selector to use to perform the comparison, which allows you to specify other comparison selectors, such as [`localizedStandardCompare(_:)`](nsstring/localizedstandardcompare(__)~64c562.md) and [`localizedCaseInsensitiveCompare(_:)`](nsstring/localizedcaseinsensitivecompare(__)~642fb4.md). Sorting raises an exception if the objects don’t respond to the sort descriptor’s comparison selector.

You can use sort descriptors for the following:

- Sorting an array (an instance of [`NSArray`](nsarray.md) or [`NSMutableArray`](nsmutablearray.md) — see [`sortedArray(using:)`](nsarray/sortedarray(using_)-82wi1~f5cfe5.md) and [`sort(using:)`](nsmutablearray/sort(using_)-4eh07~e5eb09.md))
- Comparing two objects directly (see [`compare(_:to:)`](nssortdescriptor/compare(__to_)~ccc8e7.md))
- Specifying the order of objects that return from a Core Data fetch request (see [`sortDescriptors`](../coredata/nsfetchrequest/sortdescriptors.md))

## Topics

### Creating a Sort Descriptor

- [`init(key:ascending:)`](nssortdescriptor/init(key_ascending_)~14e8c8.md) — Creates a sort descriptor with a specified string key path and sort order.
- [`init(key:ascending:selector:)`](nssortdescriptor/init(key_ascending_selector_)~b2cd15.md) — Creates a sort descriptor with a specified string key path, ordering, and comparison selector.
- [`init(keyPath:ascending:)`](nssortdescriptor/init(keypath_ascending_)~25e2d4.md) — Creates a sort descriptor with a specified key path and ordering.
- [`init(key:ascending:comparator:)`](nssortdescriptor/init(key_ascending_comparator_)~73141f.md) — Creates a sort descriptor with a specified string key path and ordering, and a comparator block.
- [`init(keyPath:ascending:comparator:)`](nssortdescriptor/init(keypath_ascending_comparator_)~461bbb.md) — Creates a sort descriptor with a specified key path and ordering, and a comparator block.
- [`init(coder:)`](nssortdescriptor/init(coder_)~4dd5ba.md) — Creates a sort descriptor by decoding from the coder you specify.
- [`init(_:)`](nssortdescriptor/init(__)-7qf91~be3492.md) — Creates a sort descriptor using a sort descriptor you specify. *(deprecated)*

### Getting Information About a Sort Descriptor

- [`ascending`](nssortdescriptor/ascending.md) — A Boolean value that indicates whether the receiver specifies sorting in ascending order.
- [`key`](nssortdescriptor/key.md) — The key that specifies the property to compare during sorting.
- [`keyPath`](nssortdescriptor/keypath.md) — The key path that specifies the property to compare during sorting.
- [`selector`](nssortdescriptor/selector.md) — The selector for comparing objects.
- [`comparator`](nssortdescriptor/comparator.md) — The comparator for the sort descriptor.

### Using Sort Descriptors

- [`compare(_:to:)`](nssortdescriptor/compare(__to_)~ccc8e7.md) — Returns a comparison result value that indicates the sort order of two objects.
- [`reversedSortDescriptor`](nssortdescriptor/reversedsortdescriptor.md) — Returns a sort descriptor that reverses the sort order.
- [`allowEvaluation()`](nssortdescriptor/allowevaluation().md) — Forces a securely decoded sort descriptor to allow evaluation.

### Initializers

- [`init(_:)`](nssortdescriptor/init(__)-527yl~19ebf5.md) — Creates an `NSSortDescriptor` representing the same sort as the given `SortDescriptor`.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Sorting

- [`ComparisonResult`](comparisonresult.md) — Constants that indicate sort order.
- [`SortDescriptor`](sortdescriptor.md) — A serializable description of how to sort numerics and strings.
- [`SortComparator`](sortcomparator.md) — A comparison algorithm for a specified type.
- [`ComparableComparator`](comparablecomparator.md) — A comparator that compares types according to their conformance to the comparable protocol.
- [`KeyPathComparator`](keypathcomparator.md) — A comparator that uses another sort comparator to provide the comparison of values at a key path.
- [`SortOrder`](sortorder.md) — The orderings that you can perform sorts with.
