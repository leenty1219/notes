---
title: "NSKeyedArchiver"
path: /documentation/foundation/nskeyedarchiver
url: https://developer.apple.com/documentation/foundation/nskeyedarchiver
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSKeyedArchiver

*Class*

An encoder that stores an object’s data to an archive referenced by keys.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSKeyedArchiver
```

## Overview

[`NSKeyedArchiver`](nskeyedarchiver.md), a concrete subclass of [`NSCoder`](nscoder.md), provides a way to encode objects (and scalar values) into an architecture-independent format suitable for storage in a file. When you archive a set of objects, the archiver writes the class information and instance variables for each object to the archive. The companion class [`NSKeyedUnarchiver`](nskeyedunarchiver.md) decodes the data in an archive and creates a set of objects equivalent to the original set.

A keyed archive differs from a non-keyed archive in that all the objects and values encoded into the archive have names, or keys. When decoding a non-keyed archive, the decoder must decode values in the same order the original encoder used. When decoding a keyed archive, the decoder requests values by name, meaning it can decode values out of sequence or not at all. Keyed archives, therefore, provide better support for forward and backward compatibility.

The keys given to encoded values must be unique only within the scope of the currently-encoding object. A keyed archive is hierarchical, so the keys used by object A to encode its instance variables don’t conflict with the keys used by object B. This is true even if A and B are instances of the same class. Within a single object, however, the keys used by a subclass can conflict with keys used in its superclasses.

An [`NSArchiver`](nsarchiver.md) object can write the archive data to a file or to a mutable-data object (an instance of [`NSMutableData`](nsmutabledata.md)) that you provide.

## Topics

### Creating a Keyed Archiver

- [`init(requiringSecureCoding:)`](nskeyedarchiver/init(requiringsecurecoding_)~78acb9.md) — Creates an archiver to encode data, and optionally disables secure coding.
- [`init()`](nskeyedarchiver/init().md) — Initializes an archiver to encode data. *(deprecated)*
- [`init(forWritingWith:)`](nskeyedarchiver/init(forwritingwith_)~5047bd.md) — Initializes an archiver to encode data into a given a mutable-data object. *(deprecated)*

### Archiving Data

- [`archivedData(withRootObject:requiringSecureCoding:)`](nskeyedarchiver/archiveddata(withrootobject_requiringsecurecoding_)~28ecff.md) — Encodes an object graph with the given root object into a data representation, optionally requiring secure coding.
- [`finishEncoding()`](nskeyedarchiver/finishencoding().md) — Instructs the receiver to construct the final data stream.
- [`encodedData`](nskeyedarchiver/encodeddata.md) — The encoded data for the archiver.
- [`outputFormat`](nskeyedarchiver/outputformat.md) — The format in which the receiver encodes its data.
- [`requiresSecureCoding`](nskeyedarchiver/requiressecurecoding.md) — Indicates whether the archiver requires all archived classes to resist object substitution attacks.
- [`archivedData(withRootObject:)`](nskeyedarchiver/archiveddata(withrootobject_)~fb3537.md) — Returns a data object that contains the encoded form of the object graph formed by the given root object. *(deprecated)*
- [`archiveRootObject(_:toFile:)`](nskeyedarchiver/archiverootobject(__tofile_)~3c8130.md) — Archives an object graph rooted at a given object to a file at a given path. *(deprecated)*

### Encoding Data and Objects

- [`encodeEncodable(_:forKey:)`](nskeyedarchiver/encodeencodable(__forkey_)~ab882e.md) — Encodes a given value and associates it with a key.
- [`encode(_:forKey:)`](nskeyedarchiver/encode(__forkey_)-9pxhm~805d00.md) — Encodes a given Boolean value and associates it with a key.
- [`encodeBytes(_:length:forKey:)`](nskeyedarchiver/encodebytes(__length_forkey_)~95b472.md) — Encodes a given number of bytes from a given C array of bytes and associates them with a key.
- [`encodeConditionalObject(_:forKey:)`](nskeyedarchiver/encodeconditionalobject(__forkey_)~a0209d.md) — Encodes a reference to a given object and associates it with a key only if it has been unconditionally encoded elsewhere in the archive.
- [`encode(_:forKey:)`](nskeyedarchiver/encode(__forkey_)-1mkfl~937d3d.md) — Encodes a given `double` value and associates it with a key.
- [`encode(_:forKey:)`](nskeyedarchiver/encode(__forkey_)-67rcs~7e776b.md) — Encodes a given `float` value and associates it with a key.
- [`encode(_:forKey:)`](nskeyedarchiver/encode(__forkey_)-5i7tc~f9fa12.md) — Encodes a given 32-bit integer value and associates it with a key.
- [`encode(_:forKey:)`](nskeyedarchiver/encode(__forkey_)-ycdd~9aeaa0.md) — Encodes a given 64-bit integer value and associates it with a key.
- [`encode(_:forKey:)`](nskeyedarchiver/encode(__forkey_)-9f4n9~74ca1b.md) — Encodes a given object and associates it with a given key.

### Managing the Delegate

- [`delegate`](nskeyedarchiver/delegate.md) — The archiver’s delegate.

### Managing Classes and Class Names

- [`setClassName(_:for:)`](nskeyedarchiver/setclassname(__for_)-swift.type.method~74ceb9.md) — Sets a global translation mapping to encode instances of a given class with the provided name, rather than their real name.
- [`className(for:)`](nskeyedarchiver/classname(for_)-swift.type.method~965e5a.md) — Returns the class name with which the archiver class encodes instances of a given class.
- [`setClassName(_:for:)`](nskeyedarchiver/setclassname(__for_)-swift.method~b358f2.md) — Sets a mapping for this archiver to encode instances of a given class with the provided name, rather than their real name.
- [`className(for:)`](nskeyedarchiver/classname(for_)-swift.method~0bf27c.md) — Returns the class name with which this archiver encodes instances of a given class.

### Constants

- [Keyed Archiving Exception Names](keyed-archiving-exception-names.md) — Names of exceptions raised by this class if problems occur while creating an archive.
- [Keyed Archiver Root Object Key](keyed-archiver-root-object-key.md) — Keys that the archiver uses in the hierarchy of encoded objects.

### Initializers

- [`init(forWritingWithMutableData:)`](nskeyedarchiver/init(forwritingwithmutabledata_)~48842a.md) *(deprecated)*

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

### Keyed Archivers

- [`NSKeyedArchiverDelegate`](nskeyedarchiverdelegate.md) — The optional methods implemented by the delegate of a keyed archiver.
- [`NSKeyedUnarchiver`](nskeyedunarchiver.md) — A decoder that restores data from an archive referenced by keys.
- [`NSKeyedUnarchiverDelegate`](nskeyedunarchiverdelegate.md) — The optional methods implemented by the delegate of a keyed unarchiver.
- [`NSCoder`](nscoder.md) — An abstract class that serves as the basis for objects that enable archiving and distribution of other objects.
- [`NSSecureUnarchiveFromDataTransformer`](nssecureunarchivefromdatatransformer.md) — A value transformer that converts data to and from classes that support secure coding.
