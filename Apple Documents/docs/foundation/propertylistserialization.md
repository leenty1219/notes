---
title: "PropertyListSerialization"
path: /documentation/foundation/propertylistserialization
url: https://developer.apple.com/documentation/foundation/propertylistserialization
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# PropertyListSerialization

*Class*

An object that converts between a property list and one of several serialized representations.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class PropertyListSerialization
```

## Overview

The [`PropertyListSerialization`](propertylistserialization.md) class provides methods that convert a property list to and from several serialized formats. A property list is itself an array or dictionary that contains only [`NSData`](nsdata.md), [`NSString`](nsstring.md), [`NSArray`](nsarray.md), [`NSDictionary`](nsdictionary.md), [`NSDate`](nsdate.md), and [`NSNumber`](nsnumber.md) objects.

Property list objects are toll-free bridged with their respective Core Foundation types ([`CFData`](../corefoundation/cfdata.md), [`CFString`](../corefoundation/cfstring.md), and so on). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2)  for more information on toll-free bridging.

## Topics

### Serializing a Property List

- [`data(fromPropertyList:format:options:)`](propertylistserialization/data(frompropertylist_format_options_)~f37f57.md) — Returns an `NSData` object containing a given property list in a specified format.
- [`writePropertyList(_:to:format:options:error:)`](propertylistserialization/writepropertylist(__to_format_options_error_)~1b9f4a.md) — Writes a property list to the specified stream.
- [`PropertyListSerialization.WriteOptions`](propertylistserialization/writeoptions.md)

### Deserializing a Property List

- [`propertyList(from:options:format:)`](propertylistserialization/propertylist(from_options_format_)~1cee07.md) — Creates and returns a property list from the specified data.
- [`propertyList(with:options:format:)`](propertylistserialization/propertylist(with_options_format_)~6abfe9.md) — Creates and returns a property list by reading from the specified stream.

### Validating a Property List

- [`propertyList(_:isValidFor:)`](propertylistserialization/propertylist(__isvalidfor_)~369801.md) — Returns a Boolean value that indicates whether a given property list is valid for a given format.

### Obsolete Methods

- [`dataFromPropertyList(_:format:errorDescription:)`](propertylistserialization/datafrompropertylist(__format_errordescription_)~a84ad6.md) — This method is obsolete and will be deprecated soon. *(deprecated)*
- [`propertyListFromData(_:mutabilityOption:format:errorDescription:)`](propertylistserialization/propertylistfromdata(__mutabilityoption_format_errordescription_)~57b2ed.md) — This method is deprecated. Use [`data(fromPropertyList:format:options:)`](propertylistserialization/data(frompropertylist_format_options_)~f37f57.md) instead. *(deprecated)*

### Constants

- [`PropertyListSerialization.MutabilityOptions`](propertylistserialization/mutabilityoptions.md) — These constants specify mutability options in property lists.
- [`PropertyListSerialization.PropertyListFormat`](propertylistserialization/propertylistformat.md) — These constants are used to specify a property list serialization format.
- [`PropertyListSerialization.ReadOptions`](propertylistserialization/readoptions.md) — The only read options supported are described in [`PropertyListSerialization.MutabilityOptions`](propertylistserialization/mutabilityoptions.md).

### Error Codes

- [`NSPropertyListReadCorruptError`](nspropertylistreadcorrupterror-swift.var.md) — Parsing of the property list failed.
- [`NSPropertyListReadUnknownVersionError`](nspropertylistreadunknownversionerror-swift.var.md) — The version number of the property list cannot be determined.
- [`NSPropertyListReadStreamError`](nspropertylistreadstreamerror-swift.var.md) — Reading of the property list failed.
- [`NSPropertyListWriteStreamError`](nspropertylistwritestreamerror-swift.var.md) — Writing to the property list failed.
- [`NSPropertyListWriteInvalidError`](nspropertylistwriteinvaliderror-swift.var.md) — Writing failed because of an invalid property list object, or an invalid property list type was specified.
- [`NSPropertyListErrorMinimum`](nspropertylisterrorminimum-swift.var.md) — The start of the range of error codes reserved for property list errors.
- [`NSPropertyListErrorMaximum`](nspropertylisterrormaximum-swift.var.md) — The end of the range of error codes reserved for property list errors.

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

### Property Lists

- [`PropertyListEncoder`](propertylistencoder.md) — An object that encodes instances of data types to a property list.
- [`PropertyListDecoder`](propertylistdecoder.md) — An object that decodes instances of data types from a property list.
