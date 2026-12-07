---
title: "NSUnarchiver"
path: /documentation/foundation/nsunarchiver
url: https://developer.apple.com/documentation/foundation/nsunarchiver
kind: class
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# NSUnarchiver

*Class*

A decoder that restores data from an archive.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
class NSUnarchiver
```

## Overview

[`NSUnarchiver`](nsunarchiver.md), a concrete subclass of [`NSCoder`](nscoder.md), defines methods for decoding a set of Objective-C objects from an archive. Such archives are produced by objects of the [`NSArchiver`](nsarchiver.md) class.

In macOS 10.2 and later, [`NSArchiver`](nsarchiver.md) and [`NSUnarchiver`](nsunarchiver.md) have been replaced by [`NSKeyedArchiver`](nskeyedarchiver.md) and [`NSKeyedUnarchiver`](nskeyedunarchiver.md) respectively—see [Archives and Serializations Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Archiving/Archiving.html#//apple_ref/doc/uid/10000047i).

## Topics

### Initializing an NSUnarchiver

- [`init(forReadingWith:)`](nsunarchiver/init(forreadingwith_)~5bd537.md) — Returns an `NSUnarchiver` object initialized to read an archive from a given data object. *(deprecated)*

### Decoding objects

- [`unarchiveObject(with:)`](nsunarchiver/unarchiveobject(with_)~18cc91.md) — Decodes and returns the object archived in a given `NSData` object. *(deprecated)*
- [`unarchiveObject(withFile:)`](nsunarchiver/unarchiveobject(withfile_)~bc8d41.md) — Decodes and returns the object archived in the file `path`. *(deprecated)*

### Managing an NSUnarchiver

- [`isAtEnd`](nsunarchiver/isatend.md) — A Boolean value that indicates whether the receiver has reached the end of the encoded data while decoding. *(deprecated)*
- [`systemVersion`](nsunarchiver/systemversion-swift.property.md) — The system version number in effect when the archive was created. *(deprecated)*

### Substituting classes or objects

- [`classNameDecoded(forArchiveClassName:)`](nsunarchiver/classnamedecoded(forarchiveclassname_)-swift.type.method~5031d2.md) — Returns the name of the class used when instantiating objects whose ostensible class, according to the archived data, is a given name. *(deprecated)*
- [`decodeClassName(_:asClassName:)`](nsunarchiver/decodeclassname(__asclassname_)-swift.type.method~1bac77.md) — Instructs instances of `NSUnarchiver` to use the class with a given name when instantiating objects whose ostensible class, according to the archived data, is another given name. *(deprecated)*
- [`classNameDecoded(forArchiveClassName:)`](nsunarchiver/classnamedecoded(forarchiveclassname_)-swift.method~b2be46.md) — Returns the name of the class that will be used when instantiating objects whose ostensible class, according to the archived data, is a given name. *(deprecated)*
- [`decodeClassName(_:asClassName:)`](nsunarchiver/decodeclassname(__asclassname_)-swift.method~1229b6.md) — Instructs the receiver to use the class with a given name when instantiating objects whose ostensible class, according to the archived data, is another given name. *(deprecated)*
- [`replace(_:with:)`](nsunarchiver/replace(__with_)~b329c7.md) — Causes the receiver to substitute one given object for another whenever the latter is extracted from the archive. *(deprecated)*

### Initializers

- [`init(forReadingWithData:)`](nsunarchiver/init(forreadingwithdata_)~cb7743.md) *(deprecated)*

## Relationships

### Inherits From

- [`NSCoder`](nscoder.md) — An abstract class that serves as the basis for objects that enable archiving and distribution of other objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Deprecated

- [`NSArchiver`](nsarchiver.md) — A coder that stores an object’s data to an archive. *(deprecated)*
