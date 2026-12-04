---
title: "NSMutableDictionary"
path: /documentation/foundation/nsmutabledictionary
url: https://developer.apple.com/documentation/foundation/nsmutabledictionary
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMutableDictionary

*Class*

A dynamic collection of objects associated with unique keys.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSMutableDictionary
```

## Overview

In Swift, you can use this type instead of a [`Dictionary`](../swift/dictionary.md) variable in cases that require reference semantics.

The `NSMutableDictionary` class declares the programmatic interface to objects that manage mutable associations of keys and values. It adds modification operations to the basic operations it inherits from [`NSDictionary`](nsdictionary.md).

`NSMutableDictionary` is “toll-free bridged” with its Core Foundation counterpart, [`CFMutableDictionary`](../corefoundation/cfmutabledictionary.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information on toll-free bridging.

### Setting Values Using Subscripting

In addition to the provided instance methods, such as [`setObject(_:forKey:)`](nsmutabledictionary/setobject(__forkey_)~4e79f7.md), you can access `NSDictionary` values by their keys using *subscripting*.

**Swift**

```swift
let value = "someValue"
mutableDictionary["someKey"] = value
```

**Objective-C**

```objc
id value = @"someValue";
mutableDictionary[@"someKey"] = value;
```

### Subclassing Notes

There should typically be little need to subclass `NSMutableDictionary`. If you do need to customize behavior, it is often better to consider composition rather than subclassing.

#### Methods to Override

In a subclass, you must override both of its primitive methods:

- [`setObject(_:forKey:)`](nsmutabledictionary/setobject(__forkey_)~4e79f7.md)
- [`removeObject(forKey:)`](nsmutabledictionary/removeobject(forkey_)~26fb62.md)

You must also override the primitive methods of the [`NSDictionary`](nsdictionary.md) class.

## Topics

### Creating and Initializing a Mutable Dictionary

- [`init(capacity:)`](nsmutabledictionary/init(capacity_)~5a10cc.md) — Initializes a newly allocated mutable dictionary, allocating enough memory to hold `numItems` entries.
- [`init()`](nsmutabledictionary/init().md) — Initializes a newly allocated mutable dictionary.
- [`init(sharedKeySet:)`](nsmutabledictionary/init(sharedkeyset_)~6be4a4.md) — Creates a mutable dictionary which is optimized for dealing with a known set of keys.

### Adding Entries to a Mutable Dictionary

- [`setObject(_:forKey:)`](nsmutabledictionary/setobject(__forkey_)~4e79f7.md) — Adds a given key-value pair to the dictionary.
- [`setValue(_:forKey:)`](nsmutabledictionary/setvalue(__forkey_)~d0d7c8.md) — Adds a given key-value pair to the dictionary.
- [`addEntries(from:)`](nsmutabledictionary/addentries(from_)~9a040f.md) — Adds to the receiving dictionary the entries from another dictionary.
- [`setDictionary(_:)`](nsmutabledictionary/setdictionary(__)~9d289b.md) — Sets the contents of the receiving dictionary to entries in a given dictionary.

### Removing Entries From a Mutable Dictionary

- [`removeObject(forKey:)`](nsmutabledictionary/removeobject(forkey_)~26fb62.md) — Removes a given key and its associated value from the dictionary.
- [`removeAllObjects()`](nsmutabledictionary/removeallobjects().md) — Empties the dictionary of its entries.
- [`removeObjects(forKeys:)`](nsmutabledictionary/removeobjects(forkeys_)~4c5159.md) — Removes from the dictionary entries specified by elements in a given array.

### Initializers

- [`init(OBEXHeadersData:)`](nsmutabledictionary/init(obexheadersdata_)~c357c4.md)
- [`init(OBEXHeadersData:headersDataSize:)`](nsmutabledictionary/init(obexheadersdata_headersdatasize_)~68fd88.md)
- [`init(coder:)`](nsmutabledictionary/init(coder_)~4dd5ba.md)

### Instance Methods

- [`addApplicationParameterHeader(_:length:)`](nsmutabledictionary/addapplicationparameterheader(__length_)~d4ae5d.md)
- [`addAuthorizationChallengeHeader(_:length:)`](nsmutabledictionary/addauthorizationchallengeheader(__length_)~e12a6d.md)
- [`addAuthorizationResponseHeader(_:length:)`](nsmutabledictionary/addauthorizationresponseheader(__length_)~7a4370.md)
- [`addBodyHeader(_:length:endOfBody:)`](nsmutabledictionary/addbodyheader(__length_endofbody_)~93aaad.md)
- [`addByteSequenceHeader(_:length:)`](nsmutabledictionary/addbytesequenceheader(__length_)~770eb5.md)
- [`addConnectionIDHeader(_:length:)`](nsmutabledictionary/addconnectionidheader(__length_)~7a3563.md)
- [`addCountHeader(_:)`](nsmutabledictionary/addcountheader(__)~c3a72d.md)
- [`addDescriptionHeader(_:)`](nsmutabledictionary/adddescriptionheader(__)~13cd86.md)
- [`addHTTPHeader(_:length:)`](nsmutabledictionary/addhttpheader(__length_)~4f34ca.md)
- [`addImageDescriptorHeader(_:length:)`](nsmutabledictionary/addimagedescriptorheader(__length_)~57b8c3.md)
- [`addImageHandleHeader(_:)`](nsmutabledictionary/addimagehandleheader(__)~1a1730.md)
- [`addLengthHeader(_:)`](nsmutabledictionary/addlengthheader(__)~e75c2e.md)
- [`addNameHeader(_:)`](nsmutabledictionary/addnameheader(__)~b0a52c.md)
- [`addObjectClassHeader(_:length:)`](nsmutabledictionary/addobjectclassheader(__length_)~7c7fb7.md)
- [`addTargetHeader(_:length:)`](nsmutabledictionary/addtargetheader(__length_)~a4e936.md)
- [`addTime4ByteHeader(_:)`](nsmutabledictionary/addtime4byteheader(__)~335ebf.md)
- [`addTimeISOHeader(_:length:)`](nsmutabledictionary/addtimeisoheader(__length_)~4ce0be.md)
- [`addTypeHeader(_:)`](nsmutabledictionary/addtypeheader(__)~870f46.md)
- [`addUserDefinedHeader(_:length:)`](nsmutabledictionary/adduserdefinedheader(__length_)~a341cf.md)
- [`addWhoHeader(_:length:)`](nsmutabledictionary/addwhoheader(__length_)~acf460.md)
- [`getHeaderBytes()`](nsmutabledictionary/getheaderbytes().md)

### Default Implementations

- [NSDictionary Implementations](nsmutabledictionary/nsdictionary-implementations.md)
- [NSMutableDictionary Implementations](nsmutabledictionary/nsmutabledictionary-implementations.md)

## Relationships

### Inherits From

- [`NSDictionary`](nsdictionary.md) — A static collection of objects associated with unique keys.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByDictionaryLiteral`](../swift/expressiblebydictionaryliteral.md) — A type that can be initialized using a dictionary literal.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSFastEnumeration`](nsfastenumeration.md) — A protocol that objects adopt to support fast enumeration.
- [`NSMutableCopying`](nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
