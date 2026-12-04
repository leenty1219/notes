---
title: "NSCoder"
path: /documentation/foundation/nscoder
url: https://developer.apple.com/documentation/foundation/nscoder
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCoder

*Class*

An abstract class that serves as the basis for objects that enable archiving and distribution of other objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSCoder
```

## Overview

[`NSCoder`](nscoder.md) declares the interface used by concrete subclasses to transfer objects and other values between memory and some other format. This capability provides the basis for archiving (storing objects and data on disk) and distribution (copying objects and data items between different processes or threads). The concrete subclasses provided by Foundation for these purposes are [`NSArchiver`](nsarchiver.md), [`NSUnarchiver`](nsunarchiver.md), [`NSKeyedArchiver`](nskeyedarchiver.md), [`NSKeyedUnarchiver`](nskeyedunarchiver.md), and [`NSPortCoder`](nsportcoder.md). Concrete subclasses of [`NSCoder`](nscoder.md) are “coder classes”, and instances of these classes are “coder objects” (or simply “coders”). A coder that can only encode values is an “encoder”, and one that can only decode values is a “decoder”.

[`NSCoder`](nscoder.md) operates on objects, scalars, C arrays, structures, strings, and on pointers to these types. It doesn’t handle types whose implementation varies across platforms, such as `union`, `void *`, function pointers, and long chains of pointers. A coder stores object type information along with the data, so an object decoded from a stream of bytes is normally of the same class as the object that was originally encoded into the stream. An object can change its class when encoded, however; this is described in [Archives and Serializations Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Archiving/Archiving.html#//apple_ref/doc/uid/10000047i).

The AVFoundation framework adds methods to the [`NSCoder`](nscoder.md) class to make it easier to create archives including Core Media time structures, and extract Core Media time structure from archives.

### Subclassing Notes

For details of how to create a subclass of `NSCoder`, see [Subclassing NSCoder](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Archiving/Articles/subclassing.html#//apple_ref/doc/uid/20000951) in [Archives and Serializations Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Archiving/Archiving.html#//apple_ref/doc/uid/10000047i).

## Topics

### Inspecting a Coder

- [`allowsKeyedCoding`](nscoder/allowskeyedcoding.md) — A Boolean value that indicates whether the receiver supports keyed coding of objects.
- [`containsValue(forKey:)`](nscoder/containsvalue(forkey_)~c7b4d3.md) — Returns a Boolean value that indicates whether an encoded value is available for a string.
- [`decodingFailurePolicy`](nscoder/decodingfailurepolicy-swift.property.md) — The action the coder should take when decoding fails.
- [`NSCoder.DecodingFailurePolicy`](nscoder/decodingfailurepolicy-swift.enum.md) — Policies describing the action the coder should take when encountering decode failures.

### Encoding General Data

- [`encodeArray(ofObjCType:count:at:)`](nscoder/encodearray(ofobjctype_count_at_)~041eed.md) — Encodes an array of the given Objective-C type, provided the number of items and a pointer.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-7o6mu~60833e.md) — Encodes a Boolean value and associates it with the string `key`.
- [`encodeBycopyObject(_:)`](nscoder/encodebycopyobject(__)~c3bd13.md) — An encoding method for subclasses to override such that it creates a copy, rather than a proxy, when decoded.
- [`encodeByrefObject(_:)`](nscoder/encodebyrefobject(__)~d61a6e.md) — An encoding method for subclasses to override such that it creates a proxy, rather than a copy, when decoded.
- [`encodeBytes(_:length:)`](nscoder/encodebytes(__length_)~237824.md) — Encodes a buffer of data of an unspecified type.
- [`encodeBytes(_:length:forKey:)`](nscoder/encodebytes(__length_forkey_)~95b472.md) — Encodes a buffer of data, given its length and a pointer, and associates it with a string key.
- [`encodeConditionalObject(_:)`](nscoder/encodeconditionalobject(__)~195da2.md) — An encoding method for subclasses to override to conditionally encode an object, preserving common references to it.
- [`encodeConditionalObject(_:forKey:)`](nscoder/encodeconditionalobject(__forkey_)~a0209d.md) — An encoding method for subclasses to override to conditionally encode an object, preserving common references to it, only if it has been unconditionally encoded.
- [`encode(_:)`](nscoder/encode(__)-1qd1e~61dc97.md) — Encodes a given data object.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-9xiiu~911874.md) — Encodes a double-precision floating point value and associates it with the string key.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-84cez~6fd7bd.md) — Encodes a floating point value and associates it with the string key.
- [`encodeCInt(_:forKey:)`](nscoder/encodecint(__forkey_)~283b55.md) — Encodes a C integer value and associates it with the string key.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-2dprz~b7aa14.md) — Encodes an integer value and associates it with the string key.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-5sk4z~183aae.md) — Encodes a 32-bit integer value and associates it with the string key.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-dixg~73d4ac.md) — Encodes a 64-bit integer value and associates it with the string key.
- [`encode(_:)`](nscoder/encode(__)-9648d~41c9d1.md) — Encodes an object.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-1mlmu~217d70.md) — Encodes an object and associates it with the string key.
- [`encode(_:)`](nscoder/encode(__)-75jv4~07bb1f.md) — Encodes a point.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-27lif~2c8d5f.md) — Encodes a point and associates it with the string key.
- [`encodePropertyList(_:)`](nscoder/encodepropertylist(__)~43941a.md) — Encodes a property list.
- [`encode(_:)`](nscoder/encode(__)-3c1wz~8ad489.md) — Encodes a rectangle structure.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-2knxx~784dde.md) — Encodes a rectangle structure and associates it with the string key.
- [`encodeRootObject(_:)`](nscoder/encoderootobject(__)~7aa60e.md) — An encoding method for subclasses to override to encode an interconnected group of objects, starting with the provided root object.
- [`encode(_:)`](nscoder/encode(__)-82i7c~5bff4d.md) — Encodes a size structure.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-9imtu~f2a45e.md) — Encodes a size structure and associates it with the given string key.
- [`encodeValue(ofObjCType:at:)`](nscoder/encodevalue(ofobjctype_at_)~72a2e5.md) — Encodes a value of the given type at the given address.

### Encoding Geometry-Based Data

- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-29jyx~a60f59.md) — Encodes an affine transform and associates it with the specified key in the receiver’s archive.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-7z9kc~13dd22.md) — Encodes a point and associates it with the specified key in the receiver’s archive.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-10qhm~7324d3.md) — Encodes a rectangle and associates it with the specified key in the receiver’s archive.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-6wq3n~8eb65b.md) — Encodes size information and associates it with the specified key in the coder’s archive.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-26fxa~9cdd0f.md) — Encodes vector data and associates it with the specified key in the coder’s archive.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-7oo2n~fa288a.md) — Encodes directional edge inset data and associates it with the specified key in the coder’s archive.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-44zsc~9aae5c.md) — Encodes edge inset data and associates it with the specified key in the coder’s archive.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-9d1qy~38a5b6.md) — Encodes offset data and associates it with the specified key in the coder’s archive.

### Encoding Core Media Time Structures

- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-6wbby~b71719.md) — Encodes a given Core Media time structure and associates it with a specified key.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-46lo8~38e3b5.md) — Encodes a given Core Media time range structure and associates it with a specified key.
- [`encode(_:forKey:)`](nscoder/encode(__forkey_)-8tefb~9e21ea.md) — Encodes a given Core Media time mapping structure and associates it with a specified key.

### Secure Coding

- [`requiresSecureCoding`](nscoder/requiressecurecoding.md) — Indicates whether the archiver requires all archived classes to resist object substitution attacks.
- [`allowedClasses`](nscoder/allowedclasses.md) — The set of coded classes allowed for secure coding.

### Decoding Top-Level Objects

- [`decodeObject(of:forKey:)`](nscoder/decodeobject(of_forkey_)-7tmft~2feff9.md) — Decode an object as an expected type, failing if the archived type doesn’t match.
- [`decodeObject(of:forKey:)`](nscoder/decodeobject(of_forkey_)-roif~f366d0.md) — Decode an object as one of several expected types, failing if the archived type doesn’t match any of the types.
- [`decodeTopLevelObject()`](nscoder/decodetoplevelobject().md) — Decodes a previously-encoded object. *(deprecated)*
- [`decodeTopLevelObject(forKey:)`](nscoder/decodetoplevelobject(forkey_)~9c9c5c.md) — Decodes the previously-encoded object associated by a key.
- [`decodeTopLevelObject(of:forKey:)`](nscoder/decodetoplevelobject(of_forkey_)-3w6pd~133b3d.md) — Decode an object as one of several expected types, failing if the archived type does not match.
- [`decodeTopLevelObject(of:forKey:)`](nscoder/decodetoplevelobject(of_forkey_)-5lnnn~51ad8c.md) — Decode an object as one of several expected types, failing if the archived type does not match.

### Decoding General Data

- [`decodeArray(ofObjCType:count:at:)`](nscoder/decodearray(ofobjctype_count_at_)~2a33d5.md) — Decodes an array of `count` items, whose Objective-C type is given by `itemType`.
- [`decodeBool(forKey:)`](nscoder/decodebool(forkey_)~ab49f6.md) — Decodes and returns a boolean value that was previously encoded with [`encode(_:forKey:)`](nscoder/encode(__forkey_)-7o6mu~60833e.md) and associated with the string `key`.
- [`decodeBytes(forKey:returnedLength:)`](nscoder/decodebytes(forkey_returnedlength_)~801f7f.md) — Decodes a buffer of data that was previously encoded with [`encodeBytes(_:length:forKey:)`](nscoder/encodebytes(__length_forkey_)~95b472.md) and associated with the string `key`.
- [`decodeBytes(withReturnedLength:)`](nscoder/decodebytes(withreturnedlength_)~4f72d8.md) — Decodes a buffer of data whose types are unspecified.
- [`decodeData()`](nscoder/decodedata().md) — Decodes and returns an `NSData` object that was previously encoded with [`encode(_:)`](nscoder/encode(__)-1qd1e~61dc97.md). Subclasses must override this method.
- [`decodeDouble(forKey:)`](nscoder/decodedouble(forkey_)~f24722.md) — Decodes and returns a double value that was previously encoded with either [`encode(_:forKey:)`](nscoder/encode(__forkey_)-84cez~6fd7bd.md) or [`encode(_:forKey:)`](nscoder/encode(__forkey_)-9xiiu~911874.md) and associated with the strin...
- [`decodeFloat(forKey:)`](nscoder/decodefloat(forkey_)~83b5ff.md) — Decodes and returns a float value that was previously encoded with [`encode(_:forKey:)`](nscoder/encode(__forkey_)-84cez~6fd7bd.md) or [`encode(_:forKey:)`](nscoder/encode(__forkey_)-9xiiu~911874.md) and associated with the string `key`.
- [`decodeCInt(forKey:)`](nscoder/decodecint(forkey_)~046a64.md) — Decodes and returns an int value that was previously encoded with [`encodeCInt(_:forKey:)`](nscoder/encodecint(__forkey_)~283b55.md), [`encode(_:forKey:)`](nscoder/encode(__forkey_)-2dprz~b7aa14.md), [`encode(_:forKey:)`](nscoder/encode(...
- [`decodeInteger(forKey:)`](nscoder/decodeinteger(forkey_)~392038.md) — Decodes and returns an NSInteger value that was previously encoded with [`encodeCInt(_:forKey:)`](nscoder/encodecint(__forkey_)~283b55.md), [`encode(_:forKey:)`](nscoder/encode(__forkey_)-2dprz~b7aa14.md), [`encode(_:forKey:)`](nscoder/e...
- [`decodeInt32(forKey:)`](nscoder/decodeint32(forkey_)~f9b093.md) — Decodes and returns a 32-bit integer value that was previously encoded with [`encodeCInt(_:forKey:)`](nscoder/encodecint(__forkey_)~283b55.md), [`encode(_:forKey:)`](nscoder/encode(__forkey_)-2dprz~b7aa14.md), [`encode(_:forKey:)`](nscod...
- [`decodeInt64(forKey:)`](nscoder/decodeint64(forkey_)~7fb5b8.md) — Decodes and returns a 64-bit integer value that was previously encoded with [`encodeCInt(_:forKey:)`](nscoder/encodecint(__forkey_)~283b55.md), [`encode(_:forKey:)`](nscoder/encode(__forkey_)-2dprz~b7aa14.md), [`encode(_:forKey:)`](nscod...
- [`decodeObject()`](nscoder/decodeobject().md) — Decodes and returns an object that was previously encoded with any of the `encode…Object` methods.
- [`decodeObject(forKey:)`](nscoder/decodeobject(forkey_)~c35619.md) — Decodes and returns a previously-encoded object that was previously encoded with [`encode(_:forKey:)`](nscoder/encode(__forkey_)-1mlmu~217d70.md) or [`encodeConditionalObject(_:forKey:)`](nscoder/encodeconditionalobject(__forkey_)~a0209d...
- [`decodePoint()`](nscoder/decodepoint().md) — Decodes and returns an NSPoint structure that was previously encoded with [`encode(_:)`](nscoder/encode(__)-75jv4~07bb1f.md).
- [`decodePoint(forKey:)`](nscoder/decodepoint(forkey_)~23a69c.md) — Decodes and returns an NSPoint structure that was previously encoded with [`encode(_:forKey:)`](nscoder/encode(__forkey_)-27lif~2c8d5f.md).
- [`decodePropertyList()`](nscoder/decodepropertylist().md) — Decodes a property list that was previously encoded with [`encodePropertyList(_:)`](nscoder/encodepropertylist(__)~43941a.md).
- [`decodeRect()`](nscoder/decoderect().md) — Decodes and returns an NSRect structure that was previously encoded with [`encode(_:)`](nscoder/encode(__)-3c1wz~8ad489.md).
- [`decodeRect(forKey:)`](nscoder/decoderect(forkey_)~8d0fc2.md) — Decodes and returns an NSRect structure that was previously encoded with [`encode(_:forKey:)`](nscoder/encode(__forkey_)-2knxx~784dde.md).
- [`decodeSize()`](nscoder/decodesize().md) — Decodes and returns an NSSize structure that was previously encoded with [`encode(_:)`](nscoder/encode(__)-82i7c~5bff4d.md).
- [`decodeSize(forKey:)`](nscoder/decodesize(forkey_)~8f201f.md) — Decodes and returns an NSSize structure that was previously encoded with [`encode(_:forKey:)`](nscoder/encode(__forkey_)-9imtu~f2a45e.md).
- [`decodeValue(ofObjCType:at:)`](nscoder/decodevalue(ofobjctype_at_)~ee0056.md) — Decodes a single value, whose Objective-C type is given by `valueType`. *(deprecated)*
- [`decodeValue(ofObjCType:at:size:)`](nscoder/decodevalue(ofobjctype_at_size_)~3f02bc.md) — Decodes a single value of a known type from the specified data buffer.
- [`decodePropertyList(forKey:)`](nscoder/decodepropertylist(forkey_)~a65205.md) — Returns a decoded property list for the specified key.

### Decoding Geometry-Based Data

- [`decodeCGAffineTransform(forKey:)`](nscoder/decodecgaffinetransform(forkey_)~284a77.md) — Decodes and returns the Core Graphics affine transform structure associated with the specified key in the coder’s archive.
- [`decodeCGPoint(forKey:)`](nscoder/decodecgpoint(forkey_)~2b654d.md) — Decodes and returns the Core Graphics point structure associated with the specified key in the coder’s archive.
- [`decodeCGRect(forKey:)`](nscoder/decodecgrect(forkey_)~9251a6.md) — Decodes and returns the Core Graphics rectangle structure associated with the specified key in the coder’s archive.
- [`decodeCGSize(forKey:)`](nscoder/decodecgsize(forkey_)~8a093e.md) — Decodes and returns the Core Graphics size structure associated with the specified key in the coder’s archive.
- [`decodeCGVector(forKey:)`](nscoder/decodecgvector(forkey_)~35df13.md) — Decodes and returns the Core Graphics vector data associated with the specified key in the coder’s archive.
- [`decodeDirectionalEdgeInsets(forKey:)`](nscoder/decodedirectionaledgeinsets(forkey_)~03c79a.md) — Decodes and returns the UIKit directional edge insets structure associated with the specified key in the coder’s archive.
- [`decodeUIEdgeInsets(forKey:)`](nscoder/decodeuiedgeinsets(forkey_)~ae0e14.md) — Decodes and returns the UIKit edge insets structure associated with the specified key in the coder’s archive.
- [`decodeUIOffset(forKey:)`](nscoder/decodeuioffset(forkey_)~0261c5.md) — Decodes and returns the UIKit offset structure associated with the specified key in the coder’s archive.

### Decoding Core Media Time Structures

- [`decodeTime(forKey:)`](nscoder/decodetime(forkey_)~293d08.md) — Returns the Core Media time structure associated with a given key.
- [`decodeTimeRange(forKey:)`](nscoder/decodetimerange(forkey_)~b09cd3.md) — Returns the Core Media time range structure associated with a given key.
- [`decodeTimeMapping(forKey:)`](nscoder/decodetimemapping(forkey_)~c5d124.md) — Returns the Core Media time mapping structure associated with a given key.

### Managing Decode Errors

- [`failWithError(_:)`](nscoder/failwitherror(__)~80b2a6.md) — Signals to this coder that the decode operation has failed.
- [`error`](nscoder/error.md) — An error in the top-level encode.

### Getting Version Information

- [`systemVersion`](nscoder/systemversion.md) — The system version in effect for the archive.
- [`version(forClassName:)`](nscoder/version(forclassname_)~859d4d.md) — This method is present for historical reasons and is not used with keyed archivers.

### Representing Geometric Types as Strings

- [`cgAffineTransform(for:)`](nscoder/cgaffinetransform(for_)~7f3055.md) — Returns a Core Graphics affine transform structure corresponding to the data in a given string.
- [`cgPoint(for:)`](nscoder/cgpoint(for_)~10a540.md) — Returns a Core Graphics point structure corresponding to the data in a given string.
- [`cgRect(for:)`](nscoder/cgrect(for_)~416f7c.md) — Returns a Core Graphics rectangle structure corresponding to the data in a given string.
- [`cgSize(for:)`](nscoder/cgsize(for_)~beca97.md) — Returns a Core Graphics size structure corresponding to the data in a given string.
- [`cgVector(for:)`](nscoder/cgvector(for_)~3b5a5a.md) — Returns a Core Graphics vector corresponding to the data in a given string.
- [`nsDirectionalEdgeInsets(for:)`](nscoder/nsdirectionaledgeinsets(for_)~e53f09.md) — Returns a directional edge insets structure based on data in the specified string.
- [`uiEdgeInsets(for:)`](nscoder/uiedgeinsets(for_)~5ba0ae.md) — Returns a UIKit edge insets structure based on the data in the specified string.
- [`uiOffset(for:)`](nscoder/uioffset(for_)~d2728f.md) — Returns a UIKit offset structure corresponding to the data in a given string.
- [`string(for:)`](nscoder/string(for_)-4qz0a~8adcd3.md) — Returns a string formatted to contain the data from a rectangle.
- [`string(for:)`](nscoder/string(for_)-4omzv~59e861.md) — Returns a string formatted to contain the data from a vector data structure.
- [`string(for:)`](nscoder/string(for_)-6yx6n~e8d513.md) — Returns a string formatted to contain the data from an affine transform.
- [`string(for:)`](nscoder/string(for_)-6ix86~a44b08.md) — Returns a string formatted to contain the data from a point.
- [`string(for:)`](nscoder/string(for_)-2f1xb~c86020.md) — Returns a string formatted to contain the data from a size data structure.
- [`string(for:)`](nscoder/string(for_)-hp8b~6f65a5.md) — Returns a string formatted to contain the data from a directional edge insets structure.
- [`string(for:)`](nscoder/string(for_)-26b4z~74f213.md) — Returns a string formatted to contain the data from an edge insets structure.
- [`string(for:)`](nscoder/string(for_)-454dj~e2f920.md) — Returns a string formatted to contain the data from an offset structure.

### Error Codes

- [`NSCoderErrorMaximum`](nscodererrormaximum-swift.var.md) — The end of the range of error codes reserved for coder errors.
- [`NSCoderErrorMinimum`](nscodererrorminimum-swift.var.md) — The start of the range of error codes reserved for coder errors.
- [`NSCoderReadCorruptError`](nscoderreadcorrupterror-swift.var.md) — Decoding failed due to corrupt data.
- [`NSCoderValueNotFoundError`](nscodervaluenotfounderror-swift.var.md) — The requested data wasn’t found.
- [`NSCoderInvalidValueError`](nscoderinvalidvalueerror-swift.var.md) — Data wasn’t valid to encode.

### Instance Methods

- [`decodeArrayOfObjects(ofClass:forKey:)`](nscoder/decodearrayofobjects(ofclass_forkey_)~7a35ae.md)
- [`decodeArrayOfObjects(ofClasses:forKey:)`](nscoder/decodearrayofobjects(ofclasses_forkey_)~e5adf5.md)
- [`decodeBytes(forKey:minimumLength:)`](nscoder/decodebytes(forkey_minimumlength_)~6c7492.md) — Decode bytes from the decoder for a given key. The length of the bytes must be greater than or equal to the `length` parameter. If the result exists, but is of insufficient length, then the decoder uses `failWithError` to fail the entire...
- [`decodeBytes(withMinimumLength:)`](nscoder/decodebytes(withminimumlength_)~cd3d79.md) — Decode bytes from the decoder. The length of the bytes must be greater than or equal to the `length` parameter. If the result exists, but is of insufficient length, then the decoder uses `failWithError` to fail the entire decode operatio...
- [`decodeDictionary(withKeyClass:objectClass:forKey:)`](nscoder/decodedictionary(withkeyclass_objectclass_forkey_)~447faf.md)
- [`decodeDictionary(withKeysOfClasses:objectsOfClasses:forKey:)`](nscoder/decodedictionary(withkeysofclasses_objectsofclasses_forkey_)~d9bbde.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSArchiver`](nsarchiver.md) — A coder that stores an object’s data to an archive. *(deprecated)*
- [`NSKeyedArchiver`](nskeyedarchiver.md) — An encoder that stores an object’s data to an archive referenced by keys.
- [`NSKeyedUnarchiver`](nskeyedunarchiver.md) — A decoder that restores data from an archive referenced by keys.
- [`NSUnarchiver`](nsunarchiver.md) — A decoder that restores data from an archive. *(deprecated)*
- [`NSXPCCoder`](nsxpccoder.md) — A coder that encodes and decodes objects that your app sends over an XPC connection.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Keyed Archivers

- [`NSKeyedArchiver`](nskeyedarchiver.md) — An encoder that stores an object’s data to an archive referenced by keys.
- [`NSKeyedArchiverDelegate`](nskeyedarchiverdelegate.md) — The optional methods implemented by the delegate of a keyed archiver.
- [`NSKeyedUnarchiver`](nskeyedunarchiver.md) — A decoder that restores data from an archive referenced by keys.
- [`NSKeyedUnarchiverDelegate`](nskeyedunarchiverdelegate.md) — The optional methods implemented by the delegate of a keyed unarchiver.
- [`NSSecureUnarchiveFromDataTransformer`](nssecureunarchivefromdatatransformer.md) — A value transformer that converts data to and from classes that support secure coding.
