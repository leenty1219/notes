---
title: "NSArchiver"
path: /documentation/foundation/nsarchiver
url: https://developer.apple.com/documentation/foundation/nsarchiver
kind: class
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# NSArchiver

*Class*

A coder that stores an object’s data to an archive.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
class NSArchiver
```

## Overview

[`NSArchiver`](nsarchiver.md), a concrete subclass of [`NSCoder`](nscoder.md), provides a way to encode objects into an architecture-independent format that can be stored in a file. When you archive a graph of objects, the class information and instance variables for each object are written to the archive. The companion class [`NSUnarchiver`](nsunarchiver.md) decodes the data in an archive and creates a graph of objects equivalent to the original set.

[`NSArchiver`](nsarchiver.md) stores the archive data in a mutable data object ([`NSMutableData`](nsmutabledata.md)). After encoding the objects, you can have the [`NSArchiver`](nsarchiver.md) object write this mutable data object immediately to a file, or you can retrieve the mutable data object for some other use.

In macOS 10.2 and later, [`NSArchiver`](nsarchiver.md) and [`NSUnarchiver`](nsunarchiver.md) have been replaced by [`NSKeyedArchiver`](nskeyedarchiver.md) and [`NSKeyedUnarchiver`](nskeyedunarchiver.md) respectively—see [Archives and Serializations Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Archiving/Archiving.html#//apple_ref/doc/uid/10000047i).

## Topics

### Initializing an NSArchiver

- [`init(forWritingWith:)`](nsarchiver/init(forwritingwith_)~5047bd.md) — Returns an archiver, initialized to encode stream and version information into a given mutable data object. *(deprecated)*

### Archiving data

- [`archivedData(withRootObject:)`](nsarchiver/archiveddata(withrootobject_)~fb3537.md) — Returns a data object containing the encoded form of the object graph whose root object is given. *(deprecated)*
- [`archiveRootObject(_:toFile:)`](nsarchiver/archiverootobject(__tofile_)~3c8130.md) — Creates a temporary instance of `NSArchiver` and archives an object graph by encoding it into a data object and writing the resulting data object to a specified file. *(deprecated)*
- [`encodeRootObject(_:)`](nsarchiver/encoderootobject(__)~7aa60e.md) — Archives a given object along with all the objects to which it is connected. *(deprecated)*
- [`encodeConditionalObject(_:)`](nsarchiver/encodeconditionalobject(__)~195da2.md) — Conditionally archives a given object. *(deprecated)*

### Getting the archived data

- [`archiverData`](nsarchiver/archiverdata.md) — The receiver’s archive data. *(deprecated)*

### Substituting classes or objects

- [`classNameEncoded(forTrueClassName:)`](nsarchiver/classnameencoded(fortrueclassname_)~ba4e1d.md) — Returns the name of the class used to archive instances of the class with a given true name. *(deprecated)*
- [`encodeClassName(_:intoClassName:)`](nsarchiver/encodeclassname(__intoclassname_)~b0c3c2.md) — Encodes a substitute name for the class with a given true name. *(deprecated)*
- [`replace(_:with:)`](nsarchiver/replace(__with_)~b329c7.md) — Causes the receiver to treat subsequent requests to encode a given object as though they were requests to encode another given object. *(deprecated)*

### Constants

- [Archiving Exception Names](archiving-exception-names.md) — Raised by `NSArchiver` if there are problems initializing or encoding.

### Initializers

- [`init(forWritingWithMutableData:)`](nsarchiver/init(forwritingwithmutabledata_)~48842a.md) *(deprecated)*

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

- [`NSUnarchiver`](nsunarchiver.md) — A decoder that restores data from an archive. *(deprecated)*
