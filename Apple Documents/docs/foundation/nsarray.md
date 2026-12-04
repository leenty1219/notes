---
title: "NSArray"
path: /documentation/foundation/nsarray
url: https://developer.apple.com/documentation/foundation/nsarray
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSArray

*Class*

A static ordered collection of objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSArray
```

## Mentioned in

- [Implementing Handoff in Your App](implementing-handoff-in-your-app.md)

## Overview

You can use this type in Swift instead of an [`Array`](../swift/array.md) constant in cases that require reference semantics.

`NSArray` and its subclass [`NSMutableArray`](nsmutablearray.md) manage ordered collections of objects called **arrays**. `NSArray` creates static arrays, and `NSMutableArray` creates dynamic arrays. You can use arrays when you need an ordered collection of objects.

`NSArray` is “toll-free bridged” with its Core Foundation counterpart, [`CFArray`](../corefoundation/cfarray.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information on toll-free bridging.

### Creating NSArray Objects Using Array Literals

In addition to the provided initializers, such as [`initWithObjects:`](nsarray/initwithobjects_~36b189.md), you can create an `NSArray` object using an *array literal*.

**Swift**

```swift
let array: NSArray = [someObject, "Hello, World!", 42]
```

**Objective-C**

```objc
NSArray *array = @[someObject, @"Hello, World!", @42];
```

In Objective-C, the compiler generates code that makes an underlying call to the [`init(objects:count:)`](nsarray/init(objects_count_)-7dct1~4e811d.md) method.

```objc
id objects[] = { someObject, @"Hello, World!", @42 };
NSUInteger count = sizeof(objects) / sizeof(id);
NSArray *array = [NSArray arrayWithObjects:objects
                                     count:count];
```

You should not terminate the list of objects with `nil` when using this literal syntax, and in fact `nil` is an invalid value. For more information about object literals in Objective-C, see [Working with Objects](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ProgrammingWithObjectiveC/WorkingwithObjects/WorkingwithObjects.html#//apple_ref/doc/uid/TP40011210-CH4) in [Programming with Objective-C](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ProgrammingWithObjectiveC/Introduction/Introduction.html#//apple_ref/doc/uid/TP40011210).

In Swift, the `NSArray` class conforms to the `ArrayLiteralConvertible` protocol, which allows it to be initialized with array literals. For more information about object literals in Swift, see [Literal Expression](https://developer.apple.com/library/archive/documentation/Swift/Conceptual/Swift_Programming_Language/Expressions.html#//apple_ref/doc/uid/TP40014097-CH32-ID390) in [The Swift Programming Language (Swift 4.1)](https://developer.apple.com/library/archive/documentation/Swift/Conceptual/Swift_Programming_Language/index.html#//apple_ref/doc/uid/TP40014097).

### Accessing Values Using Subscripting

In addition to the provided instance methods, such as [`object(at:)`](nsarray/object(at_)~332492.md), you can access `NSArray` values by their indexes using *subscripting*.

**Swift**

```swift
let value = array[3]
```

**Objective-C**

```objc
id value = array[3];
```

### Subclassing Notes

There is typically little reason to subclass `NSArray`. The class does well what it is designed to do—maintain an ordered collection of objects. But there are situations where a custom `NSArray` object might come in handy. Here are a few possibilities:

- Changing how `NSArray` stores the elements of its collection. You might do this for performance reasons or for better compatibility with legacy code.
- Acquiring more information about what is happening to the collection (for example, statistics gathering).

#### Methods to Override

Any subclass of `NSArray`    *must* override the primitive instance methods [`count`](nsarray/count.md) and [`object(at:)`](nsarray/object(at_)~332492.md). These methods must operate on the backing store that you provide for the elements of the collection. For this backing store you can use a static array, a standard `NSArray` object, or some other data type or mechanism. You may also choose to override, partially or fully, any other `NSArray` method for which you want to provide an alternative implementation.

You might want to implement an initializer for your subclass that is suited to the backing store that the subclass is managing. If you do, your initializer must invoke one of the designated initializers of the `NSArray` class, either [`init()`](nsarray/init().md) or [`init(objects:count:)`](nsarray/init(objects_count_)-5odxv~ae80d8.md). The `NSArray` class adopts the [`NSCopying`](nscopying.md), [`NSMutableCopying`](nsmutablecopying.md), and [`NSCoding`](nscoding.md) protocols; custom subclasses of `NSArray` should override the methods in these protocols as necessary.

Remember that `NSArray` is the public interface for a class cluster and what this entails for your subclass. You must provide the storage for your subclass and implement the primitive methods that directly act on that storage.

#### Alternatives to Subclassing

Before making a custom subclass of `NSArray`, investigate [`NSPointerArray`](nspointerarray.md) and the corresponding Core Foundation type, [`CFArray`](../corefoundation/cfarray.md). Because `NSArray` and `CFArray` are “toll-free bridged,” you can substitute a `CFArray` object for a `NSArray` object in your code (with appropriate casting). Although they are corresponding types, `CFArray` and `NSArray` do not have identical interfaces or implementations, and you can sometimes do things with `CFArray` that you cannot easily do with `NSArray`. For example, `CFArray` provides a set of callbacks, some of which are for implementing custom retain-release behavior. If you specify `NULL` implementations for these callbacks, you can easily get a non-retaining array.

If the behavior you want to add supplements that of the existing class, you could write a category on `NSArray`. Keep in mind, however, that this category will be in effect for all instances of `NSArray` that you use, and this might have unintended consequences. Alternatively, you could use composition to achieve the desired behavior.

## Topics

### Creating an Array

- [`init(object:)`](nsarray/init(object_)~3d51e2.md) — Creates and returns an array containing a given object.
- [`init(objects:count:)`](nsarray/init(objects_count_)-7dct1~4e811d.md) — Creates and returns an array that includes a given number of objects from a given C array.

### Initializing an Array

- [`init()`](nsarray/init().md) — Initializes a newly allocated array.
- [`init(array:)`](nsarray/init(array_)-o72h~5ad643.md) — Initializes a newly allocated array by placing in it the objects contained in a given array.
- [`init(array:copyItems:)`](nsarray/init(array_copyitems_)~74a8f6.md) — Initializes a newly allocated array using `anArray` as the source of data objects for the array.
- [`init(contentsOfFile:)`](nsarray/init(contentsoffile_)~e5815b.md) — Initializes a newly allocated array with the contents of the file specified by a given path. *(deprecated)*
- [`init(objects:count:)`](nsarray/init(objects_count_)-5odxv~ae80d8.md) — Initializes a newly allocated array to include a given number of objects from a given C array.

### Querying an Array

- [`contains(_:)`](nsarray/contains(__)~6f3567.md) — Returns a Boolean value that indicates whether a given object is present in the array.
- [`count`](nsarray/count.md) — The number of objects in the array.
- [`firstObject`](nsarray/firstobject.md) — The first object in the array.
- [`lastObject`](nsarray/lastobject.md) — The last object in the array.
- [`object(at:)`](nsarray/object(at_)~332492.md) — Returns the object located at the specified index.
- [`subscript(_:)`](nsarray/subscript(__)~a99b68.md) — Returns the object at the specified index.
- [`objects(at:)`](nsarray/objects(at_)~6cc4ef.md) — Returns an array containing the objects in the array at the indexes specified by a given index set.
- [`objectEnumerator()`](nsarray/objectenumerator().md) — Returns an enumerator object that lets you access each object in the array.
- [`reverseObjectEnumerator()`](nsarray/reverseobjectenumerator().md) — Returns an enumerator object that lets you access each object in the array, in reverse order.

### Finding Objects in an Array

- [`index(of:)`](nsarray/index(of_)~d777b6.md) — Returns the lowest index whose corresponding array value is equal to a given object.
- [`index(of:in:)`](nsarray/index(of_in_)~34dd7f.md) — Returns the lowest index within a specified range whose corresponding array value is equal to a given object .
- [`indexOfObjectIdentical(to:)`](nsarray/indexofobjectidentical(to_)~81a094.md) — Returns the lowest index whose corresponding array value is identical to a given object.
- [`indexOfObjectIdentical(to:in:)`](nsarray/indexofobjectidentical(to_in_)~9e1d2a.md) — Returns the lowest index within a specified range whose corresponding array value is equal to a given object .
- [`indexOfObject(passingTest:)`](nsarray/indexofobject(passingtest_)~13fdcb.md) — Returns the index of the first object in the array that passes a test in a given block.
- [`indexOfObject(options:passingTest:)`](nsarray/indexofobject(options_passingtest_)~c90ad0.md) — Returns the index of an object in the array that passes a test in a given block for a given set of enumeration options.
- [`indexOfObject(at:options:passingTest:)`](nsarray/indexofobject(at_options_passingtest_)~e53aab.md) — Returns the index, from a given set of indexes, of the first object in the array that passes a test in a given block for a given set of enumeration options.
- [`indexesOfObjects(passingTest:)`](nsarray/indexesofobjects(passingtest_)~071e2b.md) — Returns the indexes of objects in the array that pass a test in a given block.
- [`indexesOfObjects(options:passingTest:)`](nsarray/indexesofobjects(options_passingtest_)~024bf2.md) — Returns the indexes of objects in the array that pass a test in a given block for a given set of enumeration options.
- [`indexesOfObjects(at:options:passingTest:)`](nsarray/indexesofobjects(at_options_passingtest_)~d66ea2.md) — Returns the indexes, from a given set of indexes, of objects in the array that pass a test in a given block for a given set of enumeration options.
- [`index(of:inSortedRange:options:usingComparator:)`](nsarray/index(of_insortedrange_options_usingcomparator_)~a65990.md) — Returns the index, within a specified range, of an object compared with elements in the array using a given `NSComparator` block.

### Sending Messages to Elements

- [`enumerateObjects(_:)`](nsarray/enumerateobjects(__)~b60924.md) — Executes a given closure or block using each object in the array, starting with the first object and continuing through the array to the last object.
- [`enumerateObjects(options:using:)`](nsarray/enumerateobjects(options_using_)~fef243.md) — Executes a given closure or block using each object in the array with the specified options.
- [`enumerateObjects(at:options:using:)`](nsarray/enumerateobjects(at_options_using_)~becdab.md) — Executes a given block using the objects in the array at the specified indexes.

### Comparing Arrays

- [`firstObjectCommon(with:)`](nsarray/firstobjectcommon(with_)~70e6c4.md) — Returns the first object contained in the receiving array that’s equal to an object in another given array.
- [`isEqual(to:)`](nsarray/isequal(to_)~36f94a.md) — Compares the receiving array to another array.

### Deriving New Arrays

- [`adding(_:)`](nsarray/adding(__)~2866f2.md) — Returns a new array that is a copy of the receiving array with a given object added to the end.
- [`addingObjects(from:)`](nsarray/addingobjects(from_)~b5f49c.md) — Returns a new array that is a copy of the receiving array with the objects contained in another array added to the end.
- [`filtered(using:)`](nsarray/filtered(using_)~69aca4.md) — Evaluates a given predicate against each object in the receiving array and returns a new array containing the objects for which the predicate returns true.
- [`subarray(with:)`](nsarray/subarray(with_)~083a5b.md) — Returns a new array containing the receiving array’s elements that fall within the limits specified by a given range.

### Sorting

- [`sortedArrayHint`](nsarray/sortedarrayhint.md) — Analyzes the array and returns a “hint” that speeds the sorting of the array when the hint is supplied to [`sortedArray(_:context:hint:)`](nsarray/sortedarray(__context_hint_)~49123a.md).
- [`sortedArray(_:context:)`](nsarray/sortedarray(__context_)~f5b4d0.md) — Returns a new array that lists the receiving array’s elements in ascending order as defined by the comparison function `comparator`.
- [`sortedArray(_:context:hint:)`](nsarray/sortedarray(__context_hint_)~49123a.md) — Returns a new array that lists the receiving array’s elements in ascending order as defined by the comparison function `comparator`.
- [`sortedArray(using:)`](nsarray/sortedarray(using_)-82wi1~f5cfe5.md) — Returns a copy of the receiving array sorted as specified by a given array of sort descriptors.
- [`sortedArray(using:)`](nsarray/sortedarray(using_)-9nhh9~68e22d.md) — Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given selector.
- [`sortedArray(comparator:)`](nsarray/sortedarray(comparator_)~c50a34.md) — Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given `NSComparator` block.
- [`sortedArray(options:usingComparator:)`](nsarray/sortedarray(options_usingcomparator_)~2ec856.md) — Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given `NSComparator` block.
- [`Comparator`](comparator.md) — Defines the signature for a block object used for comparison operations.

### Working with String Elements

- [`componentsJoined(by:)`](nsarray/componentsjoined(by_)~8d3896.md) — Constructs and returns an `NSString` object that is the result of interposing a given separator between the elements of the array.

### Creating a Description

- [`description`](nsarray/description.md) — A string that represents the contents of the array, formatted as a property list.
- [`description(withLocale:)`](nsarray/description(withlocale_)~61f96a.md) — Returns a string that represents the contents of the array, formatted as a property list.
- [`description(withLocale:indent:)`](nsarray/description(withlocale_indent_)~f1fc92.md) — Returns a string that represents the contents of the array, formatted as a property list.

### Storing Arrays

- [`write(toFile:atomically:)`](nsarray/write(tofile_atomically_)~b6f42a.md) — Writes the contents of the array to a file at a given path. *(deprecated)*
- [`write(to:atomically:)`](nsarray/write(to_atomically_)~8021e2.md) — Writes the contents of the array to the location specified by a given URL. *(deprecated)*

### Collecting Paths

- [`pathsMatchingExtensions(_:)`](nsarray/pathsmatchingextensions(__)~0c8f11.md) — Returns an array containing all the pathname elements in the receiving array that have filename extensions from a given array.

### Key-Value Observing

- [`addObserver(_:forKeyPath:options:context:)`](nsarray/addobserver(__forkeypath_options_context_)~f8b213.md) — Raises an exception.
- [`removeObserver(_:forKeyPath:)`](nsarray/removeobserver(__forkeypath_)~1f2c25.md) — Raises an exception.
- [`removeObserver(_:forKeyPath:context:)`](nsarray/removeobserver(__forkeypath_context_)~a12129.md) — Raises an exception.
- [`removeObserver(_:fromObjectsAt:forKeyPath:context:)`](nsarray/removeobserver(__fromobjectsat_forkeypath_context_)~ed7c26.md) — Raises an exception.
- [`addObserver(_:toObjectsAt:forKeyPath:options:context:)`](nsarray/addobserver(__toobjectsat_forkeypath_options_context_)~831a95.md) — Registers an observer to receive key value observer notifications for the specified key-path relative to the objects at the indexes.
- [`removeObserver(_:fromObjectsAt:forKeyPath:)`](nsarray/removeobserver(__fromobjectsat_forkeypath_)~fc2400.md) — Removes `anObserver` from all key value observer notifications associated with the specified `keyPath` relative to the array’s objects at `indexes`.

### Key-Value Coding

- [`setValue(_:forKey:)`](nsarray/setvalue(__forkey_)~d0d7c8.md) — Invokes [`setValue(_:forKey:)`](nsarray/setvalue(__forkey_)~d0d7c8.md) on each of the array’s items using the specified `value` and `key`.
- [`value(forKey:)`](nsarray/value(forkey_)~1e7783.md) — Returns an array containing the results of invoking [`value(forKey:)`](nsarray/value(forkey_)~1e7783.md) using `key` on each of the array’s objects.

### Randomly Shuffling an Array

- [`shuffled()`](nsarray/shuffled().md) — Returns a new array that lists this array’s elements in a random order.
- [`shuffled(using:)`](nsarray/shuffled(using_)~4090d6.md) — Returns a new array that lists this array’s elements in a random order, using the specified random source.

### Comparing with Another Array

- [`NSOrderedCollectionDifference`](nsorderedcollectiondifference.md) — An object representing the difference between two ordered collections.
- [`NSOrderedCollectionDifferenceCalculationOptions`](nsorderedcollectiondifferencecalculationoptions.md) — Constants that specify the options to use when creating an ordered collection difference.

### New Methods

- [`init(coder:)`](nsarray/init(coder_)~4dd5ba.md)

### Constants

- [`NSBinarySearchingOptions`](nsbinarysearchingoptions.md) — Options for searches and insertions using [`index(of:inSortedRange:options:usingComparator:)`](nsarray/index(of_insortedrange_options_usingcomparator_)~a65990.md).

### Initializers

- [`init(array:)`](nsarray/init(array_)-9rh7~f110a9.md) — Initializes a newly allocated array by placing in it the objects contained in a given array.
- [`init(contentsOf:)`](nsarray/init(contentsof_)~d53f41.md) — Initializes a newly allocated array with the contents of the location specified by a given URL. *(deprecated)*
- [`init(contentsOf:error:)`](nsarray/init(contentsof_error_)~0232a1.md)
- [`init(objects:)`](nsarray/init(objects_)~a3195a.md)

### Instance Methods

- [`write(to:)`](nsarray/write(to_)~d457d8.md)

### Default Implementations

- [ExpressibleByArrayLiteral Implementations](nsarray/expressiblebyarrayliteral-implementations.md)
- [NSArray Implementations](nsarray/nsarray-implementations.md)
- [Sequence Implementations](nsarray/sequence-implementations.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSMutableArray`](nsmutablearray.md) — A dynamic ordered collection of objects.

### Conforms To

- [`CKRecordValue`](../cloudkit/ckrecordvalue-c.protocol.md) — The protocol that provides strong type-checking for objects that the CloudKit framework stores on the server.
- [`CKRecordValueProtocol`](../cloudkit/ckrecordvalueprotocol.md) — A description of a CloudKit record value.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSFastEnumeration`](nsfastenumeration.md) — A protocol that objects adopt to support fast enumeration.
- [`NSMutableCopying`](nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
