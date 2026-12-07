---
title: "NSKeyedUnarchiver"
path: /documentation/foundation/nskeyedunarchiver
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiver
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSKeyedUnarchiver

*Class*

A decoder that restores data from an archive referenced by keys.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSKeyedUnarchiver
```

## Overview

[`NSKeyedUnarchiver`](nskeyedunarchiver.md) is a concrete subclass of [`NSCoder`](nscoder.md) that defines methods for decoding a set of named objects (and scalar values) from a keyed archive. The [`NSKeyedArchiver`](nskeyedarchiver.md) class produces archives that this class can decode.

The archiver creates keyed archive as a hierarchy of objects. The archiver treats each object as a namespace into which it can encode other objects. This means that an unarchiver can only decode objects encoded within the immediate scope of their parent object. Objects encoded elsewhere in the hierarchy — whether higher than, lower than, or parallel to this particular object — aren’t accessible. In this way, the keys used by a particular object to encode its instance variables need to be unique only within the scope of that object.

If you invoke one of the `decode`-prefixed methods of this class using a key that does not exist in the archive, the return value indicates failure. This value varies by decoded type. For example, if a key does not exist in an archive, [`decodeBool(forKey:)`](nskeyedunarchiver/decodebool(forkey_)~ab49f6.md) returns [`false`](../swift/false.md), [`decodeIntForKey:`](nskeyedunarchiver/decodeintforkey_~5cd3c6.md) returns `0`, and [`decodeObject(forKey:)`](nskeyedunarchiver/decodeobject(forkey_)~c35619.md) returns `nil`.

[`NSKeyedUnarchiver`](nskeyedunarchiver.md) supports limited type coercion for numeric types. You can use any of the integer decode methods to decode a value encoded as any type of integer, whether a standard `Int` or an explicit 32-bit or 64-bit integer. Likewise, you can use the `Float`- or `Double`-returning decode methods to handle value encoded as a `Float` or `Double`. If an encoded value is too large to fit within the coerced type, the decoding method throws a [`rangeException`](nsexceptionname/rangeexception.md). Further, when trying to coerce a value to an incompatible type — for example decoding an `Int` as a `Float` — the decoding method throws an [`invalidUnarchiveOperationException`](nsexceptionname/invalidunarchiveoperationexception.md).

## Topics

### Creating a Keyed Unarchiver

- [`init(forReadingFrom:)`](nskeyedunarchiver/init(forreadingfrom_)~5d234e.md) — Initializes an archiver to decode data from the specified location.
- [`init()`](nskeyedunarchiver/init().md) — Initializes an archiver to decode data. *(deprecated)*
- [`init(forReadingWith:)`](nskeyedunarchiver/init(forreadingwith_)~5bd537.md) — Initializes an archiver to decode data from the specified location. *(deprecated)*

### Unarchiving Data

- [`unarchiveTopLevelObjectWithData(_:)`](nskeyedunarchiver/unarchivetoplevelobjectwithdata(__)~5f4e1e.md) — Decodes a previously-archived object graph, and returns the root object.
- [`unarchivedObject(ofClass:from:)`](nskeyedunarchiver/unarchivedobject(ofclass_from_)~386a85.md) — Decodes a previously-archived object graph, and returns the root object as the specified type.
- [`unarchivedObject(ofClasses:from:)`](nskeyedunarchiver/unarchivedobject(ofclasses_from_)-b9t5~ae85a2.md) — Decodes a previously-archived object graph, returning the root object as one of the specified classes.
- [`unarchivedObject(ofClasses:from:)`](nskeyedunarchiver/unarchivedobject(ofclasses_from_)-3h32t~2a7807.md) — Decodes a previously-archived object graph, returning the root object as one of the specified classes.
- [`requiresSecureCoding`](nskeyedunarchiver/requiressecurecoding.md) — Indicates whether the receiver requires all unarchived classes to conform to [`NSSecureCoding`](nssecurecoding.md).
- [`unarchiveObject(with:)`](nskeyedunarchiver/unarchiveobject(with_)~18cc91.md) — Decodes and returns the object graph previously encoded by `NSKeyedArchiver` and stored in a given `NSData` object. *(deprecated)*
- [`unarchiveObject(withFile:)`](nskeyedunarchiver/unarchiveobject(withfile_)~bc8d41.md) — Decodes and returns the object graph previously encoded by `NSKeyedArchiver` written to the file at a given path. *(deprecated)*

### Decoding Data

- [`containsValue(forKey:)`](nskeyedunarchiver/containsvalue(forkey_)~c7b4d3.md) — Returns a Boolean value that indicates whether the archive contains a value for a given key within the current decoding scope.
- [`decodeDecodable(_:forKey:)`](nskeyedunarchiver/decodedecodable(__forkey_)~f53e82.md) — Decodes a decodable value associated with a given key.
- [`decodeTopLevelDecodable(_:forKey:)`](nskeyedunarchiver/decodetopleveldecodable(__forkey_)~f53a7b.md) — Decodes a top-level decodable value associated with a given key.
- [`decodeBool(forKey:)`](nskeyedunarchiver/decodebool(forkey_)~ab49f6.md) — Decodes a Boolean value associated with a given key.
- [`decodeBytes(forKey:returnedLength:)`](nskeyedunarchiver/decodebytes(forkey_returnedlength_)~801f7f.md) — Decodes a stream of bytes associated with a given key.
- [`decodeDouble(forKey:)`](nskeyedunarchiver/decodedouble(forkey_)~f24722.md) — Decodes a double-precision floating-point value associated with a given key.
- [`decodeFloat(forKey:)`](nskeyedunarchiver/decodefloat(forkey_)~83b5ff.md) — Decodes a single-precision floating-point value associated with a given key.
- [`decodeInt32(forKey:)`](nskeyedunarchiver/decodeint32(forkey_)~f9b093.md) — Decodes a 32-bit integer value associated with a given key.
- [`decodeInt64(forKey:)`](nskeyedunarchiver/decodeint64(forkey_)~7fb5b8.md) — Decodes a 64-bit integer value associated with a given key.
- [`decodeObject(forKey:)`](nskeyedunarchiver/decodeobject(forkey_)~c35619.md) — Decodes and returns an object associated with a given key.
- [`finishDecoding()`](nskeyedunarchiver/finishdecoding().md) — Tells the receiver that you are finished decoding objects.
- [`decodingFailurePolicy`](nskeyedunarchiver/decodingfailurepolicy.md) — The action to take when this unarchiver fails to decode an entry.

### Managing the Delegate

- [`delegate`](nskeyedunarchiver/delegate.md) — The receiver’s delegate.

### Managing Class Names

- [`setClass(_:forClassName:)`](nskeyedunarchiver/setclass(__forclassname_)-swift.type.method~876781.md) — Sets a global translation mapping to decode objects encoded with a given class name as instances of a given class instead.
- [`class(forClassName:)`](nskeyedunarchiver/class(forclassname_)-swift.type.method~5622a3.md) — Returns the class from which this unarchiver instantiates an encoded object with a given class name.
- [`setClass(_:forClassName:)`](nskeyedunarchiver/setclass(__forclassname_)-swift.method~68be5f.md) — Sets a translation mapping on this unarchiver to decode objects encoded with a given class name as instances of a given class instead.
- [`class(forClassName:)`](nskeyedunarchiver/class(forclassname_)-swift.method~9ca55c.md) — Returns the class from which this unarchiver instantiates an encoded object with a given class name.

### Constants

- [Keyed Unarchiving Exception Names](keyed-unarchiving-exception-names.md) — Names of exceptions that are raised by `NSKeyedUnarchiver` if there is a problem extracting an archive.

### Initializers

- [`init(forReadingFromData:)`](nskeyedunarchiver/init(forreadingfromdata_)~c0f990.md)
- [`init(forReadingWithData:)`](nskeyedunarchiver/init(forreadingwithdata_)~cb7743.md) *(deprecated)*

### Type Methods

- [`unarchivedArrayOfObjects(ofClass:from:)`](nskeyedunarchiver/unarchivedarrayofobjects(ofclass_from_)~aa8ac1.md)
- [`unarchivedArrayOfObjects(ofClasses:from:)`](nskeyedunarchiver/unarchivedarrayofobjects(ofclasses_from_)~b10d0a.md)
- [`unarchivedDictionary(keysOfClasses:objectsOfClasses:from:)`](nskeyedunarchiver/unarchiveddictionary(keysofclasses_objectsofclasses_from_)~f7ce01.md)
- [`unarchivedDictionary(ofKeyClass:objectClass:from:)`](nskeyedunarchiver/unarchiveddictionary(ofkeyclass_objectclass_from_)~8a9950.md)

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

- [`NSKeyedArchiver`](nskeyedarchiver.md) — An encoder that stores an object’s data to an archive referenced by keys.
- [`NSKeyedArchiverDelegate`](nskeyedarchiverdelegate.md) — The optional methods implemented by the delegate of a keyed archiver.
- [`NSKeyedUnarchiverDelegate`](nskeyedunarchiverdelegate.md) — The optional methods implemented by the delegate of a keyed unarchiver.
- [`NSCoder`](nscoder.md) — An abstract class that serves as the basis for objects that enable archiving and distribution of other objects.
- [`NSSecureUnarchiveFromDataTransformer`](nssecureunarchivefromdatatransformer.md) — A value transformer that converts data to and from classes that support secure coding.
