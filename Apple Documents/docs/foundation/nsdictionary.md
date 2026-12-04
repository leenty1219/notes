---
title: "NSDictionary"
path: /documentation/foundation/nsdictionary
url: https://developer.apple.com/documentation/foundation/nsdictionary
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSDictionary

*Class*

A static collection of objects associated with unique keys.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSDictionary
```

## Mentioned in

- [Implementing Handoff in Your App](implementing-handoff-in-your-app.md)

## Overview

You can use this type in Swift instead of a [`Dictionary`](../swift/dictionary.md) in cases that require reference semantics.

The `NSDictionary` class declares the programmatic interface to objects that manage immutable associations of keys and values. For example, an interactive form could be represented as a dictionary, with the field names as keys, corresponding to user-entered values.

Use this class or its subclass [`NSMutableDictionary`](nsmutabledictionary.md) when you need a convenient and efficient way to retrieve data associated with an arbitrary key. `NSDictionary` creates static dictionaries, and `NSMutableDictionary` creates dynamic dictionaries. (For convenience, the term *dictionary* refers to any instance of one of these classes without specifying its exact class membership.)

A key-value pair within a dictionary is called an entry. Each entry consists of one object that represents the key and a second object that is that key’s value. Within a dictionary, the keys are unique. That is, no two keys in a single dictionary are equal (as determined by [`isEqual(_:)`](../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md)). In general, a key can be any object (provided that it conforms to the `NSCopying` protocol—see below), but note that when using key-value coding the key must be a string (see [Accessing Object Properties](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/BasicPrinciples.html#//apple_ref/doc/uid/20002170)). Neither a key nor a value can be `nil`; if you need to represent a null value in a dictionary, you should use [`NSNull`](nsnull.md).

`NSDictionary` is “toll-free bridged” with its Core Foundation counterpart, [`CFDictionary`](../corefoundation/cfdictionary.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information on toll-free bridging.

### Creating NSDictionary Objects Using Dictionary Literals

In addition to the provided initializers, such as [`init(objects:forKeys:)`](nsdictionary/init(objects_forkeys_)~32f631.md), you can create an `NSDictionary` object using a *dictionary literal*.

**Swift**

```swift
let dictionary: NSDictionary = [
    "anObject" : someObject,
    "helloString" : "Hello, World!",
    "magicNumber" : 42,
    "aValue" : someValue
]
```

**Objective-C**

```objc
NSDictionary *dictionary = @{
       @"anObject" : someObject,
    @"helloString" : @"Hello, World!",
    @"magicNumber" : @42,
         @"aValue" : someValue
};
```

In Objective-C, the compiler generates code that makes an underlying call to the [`dictionaryWithObjects:forKeys:count:`](nsdictionary/dictionarywithobjects_forkeys_count_~f3760c.md) method.

```objc
id objects[] = { someObject, @"Hello, World!", @42, someValue };
id keys[] = { @"anObject", @"helloString", @"magicNumber", @"aValue" };
NSUInteger count = sizeof(objects) / sizeof(id);
NSDictionary *dictionary = [NSDictionary dictionaryWithObjects:objects
                                                       forKeys:keys
                                                         count:count];
```

Unlike [`dictionaryWithObjectsAndKeys:`](nsdictionary/dictionarywithobjectsandkeys_~f114cd.md) and other initializers, dictionary literals specify entries in key-value order. You should not terminate the list of objects with `nil` when using this literal syntax, and in fact `nil` is an invalid value. For more information about object literals in Objective-C, see [Working with Objects](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ProgrammingWithObjectiveC/WorkingwithObjects/WorkingwithObjects.html#//apple_ref/doc/uid/TP40011210-CH4) in [Programming with Objective-C](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ProgrammingWithObjectiveC/Introduction/Introduction.html#//apple_ref/doc/uid/TP40011210).

In Swift, the `NSDictionary` class conforms to the `DictionaryLiteralConvertible` protocol, which allows it to be initialized with dictionary literals. For more information about object literals in Swift, see [Literal Expression](https://developer.apple.com/library/archive/documentation/Swift/Conceptual/Swift_Programming_Language/Expressions.html#//apple_ref/doc/uid/TP40014097-CH32-ID390) in [The Swift Programming Language (Swift 4.1)](https://developer.apple.com/library/archive/documentation/Swift/Conceptual/Swift_Programming_Language/index.html#//apple_ref/doc/uid/TP40014097).

### Accessing Values Using Subscripting

In addition to the provided instance methods, such as [`object(forKey:)`](nsdictionary/object(forkey_)~d522e8.md), you can access `NSDictionary` values by their keys using *subscripting*.

**Swift**

```swift
let value = dictionary["helloString"]
```

**Objective-C**

```objc
id value = dictionary[@"helloString"];
```

### Enumerating Entries Using for-in Loops

In addition to the provided instance methods, such as [`enumerateKeysAndObjects(_:)`](nsdictionary/enumeratekeysandobjects(__)~ac925b.md), you can enumerate `NSDictionary` entries using *for-in loops*.

**Swift**

```swift
for (key, value) in dictionary {
    print("Value: \(value) for key: \(key)")
}
```

**Objective-C**

```objc
for (NSString *key in dictionary) {
    id value = dictionary[key];
    NSLog(@"Value: %@ for key: %@", value, key);
}
```

In Objective-C, `NSDictionary` conforms to the [`NSFastEnumeration`](nsfastenumeration.md) protocol.

In Swift, `NSDictionary` conforms to the `SequenceType` protocol.

### Subclassing Notes

You generally shouldn’t need to subclass `NSDictionary`. Custom behavior can usually be achieved through composition rather than subclassing.

#### Methods to Override

If you do need to subclass `NSDictionary`, take into account that it is a [Class cluster](https://developer.apple.com/library/archive/documentation/General/Conceptual/DevPedia-CocoaCore/ClassCluster.html#//apple_ref/doc/uid/TP40008195-CH7). Any subclass must override the following primitive methods:

- [`init(objects:forKeys:count:)`](nsdictionary/init(objects_forkeys_count_)~829050.md)
- [`count`](nsdictionary/count.md)
- [`object(forKey:)`](nsdictionary/object(forkey_)~d522e8.md)
- [`keyEnumerator()`](nsdictionary/keyenumerator().md)

The other methods of `NSDictionary` operate by invoking one or more of these primitives. The non-primitive methods provide convenient ways of accessing multiple entries at once.

#### Alternatives to Subclassing

Before making a custom class of `NSDictionary`, investigate [`NSMapTable`](nsmaptable.md) and the corresponding Core Foundation type, [`CFDictionary`](../corefoundation/cfdictionary.md). Because `NSDictionary` and `CFDictionary` are “toll-free bridged,” you can substitute a `CFDictionary` object for a `NSDictionary` object in your code (with appropriate casting). Although they are corresponding types, `CFDictionary` and `NSDictionary` do not have identical interfaces or implementations, and you can sometimes do things with `CFDictionary` that you cannot easily do with `NSDictionary`.

If the behavior you want to add supplements that of the existing class, you could write a category on `NSDictionary`. Keep in mind, however, that this category will be in effect for all instances of `NSDictionary` that you use, and this might have unintended consequences. Alternatively, you could use composition to achieve the desired behavior.

## Topics

### Creating an Empty Dictionary

- [`init()`](nsdictionary/init().md) — Initializes a newly allocated dictionary.

### Creating a Dictionary from Objects and Keys

- [`init(objects:forKeys:)`](nsdictionary/init(objects_forkeys_)~32f631.md) — Initializes a newly allocated dictionary with key-value pairs constructed from the provided arrays of keys and objects.
- [`init(objects:forKeys:count:)`](nsdictionary/init(objects_forkeys_count_)~829050.md) — Initializes a newly allocated dictionary with the specified number of key-value pairs constructed from the provided C arrays of keys and objects.
- [`init(object:forKey:)`](nsdictionary/init(object_forkey_)~935c27.md) — Creates a dictionary containing a given key and value.

### Creating a Dictionary from Another Dictionary

- [`init(dictionary:)`](nsdictionary/init(dictionary_)-9fw1u~2b47d2.md) — Initializes a newly allocated dictionary by placing in it the keys and values contained in another given dictionary.
- [`init(dictionary:copyItems:)`](nsdictionary/init(dictionary_copyitems_)~34c18c.md) — Initializes a newly allocated dictionary using the objects contained in another given dictionary.
- [`init(dictionaryLiteral:)`](nsdictionary/init(dictionaryliteral_)~954fca.md) — Initializes a newly allocated dictionary from the given key-value pairs.

### Creating a Dictionary from an External Source

- [`init(contentsOfURL:error:)`](nsdictionary/init(contentsofurl_error_)~1c1f44.md) — Initializes a newly allocated dictionary using the keys and values found at a given URL.
- [`init(contentsOfFile:)`](nsdictionary/init(contentsoffile_)~e5815b.md) — Initializes a newly allocated dictionary using the keys and values found in a file at a given path. *(deprecated)*

### Creating a Dictionary from an NSCoder

- [`init(coder:)`](nsdictionary/init(coder_)~4dd5ba.md) — Creates a dictionary initialized from data in the provided unarchiver.

### Creating Key Sets for Shared-Key Optimized Dictionaries

- [`sharedKeySet(forKeys:)`](nsdictionary/sharedkeyset(forkeys_)~d3f113.md) — Creates a shared key set object for the specified keys.

### Counting Entries

- [`count`](nsdictionary/count.md) — The number of entries in the dictionary.

### Comparing Dictionaries

- [`isEqual(to:)`](nsdictionary/isequal(to_)~36f94a.md) — Returns a Boolean value that indicates whether the contents of the receiving dictionary are equal to the contents of another given dictionary.

### Accessing Keys and Values

- [`allKeys`](nsdictionary/allkeys.md) — A new array containing the dictionary’s keys, or an empty array if the dictionary has no entries.
- [`allKeys(for:)`](nsdictionary/allkeys(for_)~c32175.md) — Returns a new array containing the keys corresponding to all occurrences of a given object in the dictionary.
- [`allValues`](nsdictionary/allvalues.md) — A new array containing the dictionary’s values, or an empty array if the dictionary has no entries.
- [`value(forKey:)`](nsdictionary/value(forkey_)~1e7783.md) — Returns the value associated with a given key.
- [`objects(forKeys:notFoundMarker:)`](nsdictionary/objects(forkeys_notfoundmarker_)~b91f72.md) — Returns as a static array the set of objects from the dictionary that corresponds to the specified keys.
- [`object(forKey:)`](nsdictionary/object(forkey_)~d522e8.md) — Returns the value associated with a given key.
- [`subscript(_:)`](nsdictionary/subscript(__)-52n56~f9cfd7.md) — Returns the value associated with a given key.
- [`subscript(_:)`](nsdictionary/subscript(__)-1bt1b~466e7a.md) — Accesses the value associated with a given key.

### Enumerating Dictionaries

- [`keyEnumerator()`](nsdictionary/keyenumerator().md) — Provides an enumerator to access the keys in the dictionary.
- [`objectEnumerator()`](nsdictionary/objectenumerator().md) — Returns an enumerator object that lets you access each value in the dictionary.
- [`enumerateKeysAndObjects(_:)`](nsdictionary/enumeratekeysandobjects(__)~ac925b.md) — Applies a given block object to the entries of the dictionary.
- [`enumerateKeysAndObjects(options:using:)`](nsdictionary/enumeratekeysandobjects(options_using_)~e122ee.md) — Applies a given block object to the entries of the dictionary, with options specifying how the enumeration is performed.
- [`makeIterator()`](nsdictionary/makeiterator().md) — Returns an iterator over the elements of this sequence.

### Sorting Dictionaries

- [`keysSortedByValue(using:)`](nsdictionary/keyssortedbyvalue(using_)~a630dd.md) — Returns an array of the dictionary’s keys, in the order they would be in if the dictionary were sorted by its values.
- [`keysSortedByValue(comparator:)`](nsdictionary/keyssortedbyvalue(comparator_)~a6a863.md) — Returns an array of the dictionary’s keys, in the order they would be in if the dictionary were sorted by its values using a given comparator block.
- [`keysSortedByValue(options:usingComparator:)`](nsdictionary/keyssortedbyvalue(options_usingcomparator_)~8bfda1.md) — Returns an array of the dictionary’s keys, in the order they would be in if the dictionary were sorted by its values using a given comparator block and a specified set of options.

### Filtering Dictionaries

- [`keysOfEntries(passingTest:)`](nsdictionary/keysofentries(passingtest_)~a3886d.md) — Returns the set of keys whose corresponding value satisfies a constraint described by a block object.
- [`keysOfEntries(options:passingTest:)`](nsdictionary/keysofentries(options_passingtest_)~c3e33a.md) — Returns the set of keys whose corresponding value satisfies a constraint described by a block object.

### Storing Dictionaries

- [`write(to:)`](nsdictionary/write(to_)~d457d8.md) — Writes a property list representation of the contents of the dictionary to a given URL.
- [`write(to:atomically:)`](nsdictionary/write(to_atomically_)~8021e2.md) — Writes a property list representation of the contents of the dictionary to a given URL. *(deprecated)*
- [`write(toFile:atomically:)`](nsdictionary/write(tofile_atomically_)~b6f42a.md) — Writes a property list representation of the contents of the dictionary to a given path. *(deprecated)*

### Accessing File Attributes

- [`fileSize()`](nsdictionary/filesize().md) — Returns the file’s size, in bytes.
- [`fileType()`](nsdictionary/filetype().md) — Returns the file type.
- [`fileCreationDate()`](nsdictionary/filecreationdate().md) — Returns the file’s creation date.
- [`fileModificationDate()`](nsdictionary/filemodificationdate().md) — Returns file’s modification date.
- [`filePosixPermissions()`](nsdictionary/fileposixpermissions().md) — Returns the file’s POSIX permissions.
- [`fileOwnerAccountID()`](nsdictionary/fileowneraccountid().md) — Returns the file’s owner account ID.
- [`fileOwnerAccountName()`](nsdictionary/fileowneraccountname().md) — Returns the file’s owner account name.
- [`fileGroupOwnerAccountID()`](nsdictionary/filegroupowneraccountid().md) — Returns file’s group owner account ID.
- [`fileGroupOwnerAccountName()`](nsdictionary/filegroupowneraccountname().md) — Returns the file’s group owner account name.
- [`fileExtensionHidden()`](nsdictionary/fileextensionhidden().md) — Returns a Boolean value indicating whether the file hides its extension.
- [`fileIsImmutable()`](nsdictionary/fileisimmutable().md) — Returns a Boolean value indicating whether the file is immutable.
- [`fileIsAppendOnly()`](nsdictionary/fileisappendonly().md) — Returns a Boolean value indicating whether the file is append only.
- [`fileSystemFileNumber()`](nsdictionary/filesystemfilenumber().md) — Returns the filesystem file number.
- [`fileSystemNumber()`](nsdictionary/filesystemnumber().md) — Returns the filesystem number.
- [`fileHFSTypeCode()`](nsdictionary/filehfstypecode().md) — Returns file’s HFS type code.
- [`fileHFSCreatorCode()`](nsdictionary/filehfscreatorcode().md) — Returns the file’s HFS creator code.

### Describing a Dictionary

- [`description`](nsdictionary/description.md) — A string that represents the contents of the dictionary, formatted as a property list.
- [`descriptionInStringsFileFormat`](nsdictionary/descriptioninstringsfileformat.md) — A string that represents the contents of the dictionary, formatted in `.strings` file format.
- [`description(withLocale:)`](nsdictionary/description(withlocale_)~61f96a.md) — Returns a string object that represents the contents of the dictionary, formatted as a property list.
- [`description(withLocale:indent:)`](nsdictionary/description(withlocale_indent_)~f1fc92.md) — Returns a string object that represents the contents of the dictionary, formatted as a property list.

### Supporting Types

- [`NSDictionary.Iterator`](nsdictionary/iterator.md) — A class that you use to provide members of a dictionary, one-by-one.

### Initializers

- [`init(contentsOf:)`](nsdictionary/init(contentsof_)~d53f41.md) — Initializes a newly allocated dictionary using the keys and values found at a given URL. *(deprecated)*
- [`init(contentsOf:error:)`](nsdictionary/init(contentsof_error_)~0232a1.md) — Initializes a newly allocated dictionary using the keys and values found at a given URL.
- [`init(dictionary:)`](nsdictionary/init(dictionary_)-4gc13~bdd443.md) — Initializes a newly allocated dictionary and adds to it objects from another given dictionary.

### Default Implementations

- [ExpressibleByDictionaryLiteral Implementations](nsdictionary/expressiblebydictionaryliteral-implementations.md)
- [NSDictionary Implementations](nsdictionary/nsdictionary-implementations.md)
- [Sequence Implementations](nsdictionary/sequence-implementations.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSMutableDictionary`](nsmutabledictionary.md) — A dynamic collection of objects associated with unique keys.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByDictionaryLiteral`](../swift/expressiblebydictionaryliteral.md) — A type that can be initialized using a dictionary literal.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSFastEnumeration`](nsfastenumeration.md) — A protocol that objects adopt to support fast enumeration.
- [`NSFetchRequestResult`](../coredata/nsfetchrequestresult.md) — An abstract protocol used with parameterized fetch requests.
- [`NSMutableCopying`](nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
