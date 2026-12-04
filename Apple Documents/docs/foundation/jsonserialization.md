---
title: "JSONSerialization"
path: /documentation/foundation/jsonserialization
url: https://developer.apple.com/documentation/foundation/jsonserialization
kind: class
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# JSONSerialization

*Class*

An object that converts between JSON and the equivalent Foundation objects.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class JSONSerialization
```

## Overview

You use the [`JSONSerialization`](jsonserialization.md) class to convert JSON to Foundation objects and convert Foundation objects to JSON.

To convert a Foundation object to JSON, the object must have the following properties:

- The top level object is an [`NSArray`](nsarray.md) or [`NSDictionary`](nsdictionary.md), unless you set the [`fragmentsAllowed`](jsonserialization/writingoptions/fragmentsallowed.md) option.
- All objects are instances of [`NSString`](nsstring.md), [`NSNumber`](nsnumber.md), [`NSArray`](nsarray.md), [`NSDictionary`](nsdictionary.md), or [`NSNull`](nsnull.md).
- All dictionary keys are instances of [`NSString`](nsstring.md).
- Numbers are neither `NaN` nor infinity.

Other rules may apply. Calling [`isValidJSONObject(_:)`](jsonserialization/isvalidjsonobject(__)~a9ed4b.md) or attempting a conversion are the definitive ways to tell if the [`JSONSerialization`](jsonserialization.md) class can convert given object to JSON data.

> **Note**
>
>  On iOS 7 and later and macOS 10.9 and later, [`JSONSerialization`](jsonserialization.md) is thread safe.

## Topics

### Creating a JSON Object

- [`jsonObject(with:options:)`](jsonserialization/jsonobject(with_options_)-8demi~204c3f.md) — Returns a Foundation object from given JSON data.
- [`jsonObject(with:options:)`](jsonserialization/jsonobject(with_options_)-3afap~2097e2.md) — Returns a Foundation object from JSON data in a given stream.
- [`JSONSerialization.ReadingOptions`](jsonserialization/readingoptions.md) — Options used when creating Foundation objects from JSON data.

### Creating JSON Data

- [`data(withJSONObject:options:)`](jsonserialization/data(withjsonobject_options_)~d34788.md) — Returns JSON data from a Foundation object.
- [`writeJSONObject(_:to:options:error:)`](jsonserialization/writejsonobject(__to_options_error_)~cdce1f.md) — Writes a given JSON object to a stream.
- [`JSONSerialization.WritingOptions`](jsonserialization/writingoptions.md) — Options for writing JSON data.
- [`isValidJSONObject(_:)`](jsonserialization/isvalidjsonobject(__)~a9ed4b.md) — Returns a Boolean value that indicates whether the serializer can convert a given object to JSON data.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### JSON

- [Using JSON with custom types](using-json-with-custom-types.md) — Encode and decode JSON data, regardless of its structure, using Swift’s JSON support.
- [`JSONEncoder`](jsonencoder.md) — An object that encodes instances of a data type as JSON objects.
- [`JSONDecoder`](jsondecoder.md) — An object that decodes instances of a data type from JSON objects.
