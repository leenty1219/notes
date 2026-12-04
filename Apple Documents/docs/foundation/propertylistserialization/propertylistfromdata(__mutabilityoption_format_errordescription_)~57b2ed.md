---
title: "propertyListFromData(_:mutabilityOption:format:errorDescription:)"
path: /documentation/foundation/propertylistserialization/propertylistfromdata(_:mutabilityoption:format:errordescription:)
url: https://developer.apple.com/documentation/foundation/propertylistserialization/propertylistfromdata(_:mutabilityoption:format:errordescription:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# propertyListFromData(_:mutabilityOption:format:errorDescription:)

*Type Method*

This method is deprecated. Use [`data(fromPropertyList:format:options:)`](data(frompropertylist_format_options_)~f37f57.md) instead.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
class func propertyListFromData(_ data: Data, mutabilityOption opt: PropertyListSerialization.MutabilityOptions = [], format: UnsafeMutablePointer<PropertyListSerialization.PropertyListFormat>?, errorDescription errorString: UnsafeMutablePointer<NSString?>?) -> Any?
```

## Parameters

- `data`: A data object containing a serialized property list.
- `opt`: The options used to create the property list. For possible values, see [`PropertyListSerialization.MutabilityOptions`](mutabilityoptions.md).
- `format`: If the property list is valid, upon return contains the format. `format` can be `nil`, in which case the property list format is not returned. For possible values, see [`PropertyListSerialization.PropertyListFormat`](propertylistformat.md).
- `errorString`: Upon return, if the conversion is successful, `errorString` is `nil`. If the conversion fails, upon return contains a string describing the nature of the error.

## Return Value

A property list object corresponding to the representation in `data`. If data is not in a supported format, returns `nil`.

## See Also

### Related Documentation

- [`propertyList(from:options:format:)`](propertylist(from_options_format_)~1cee07.md) — Creates and returns a property list from the specified data.

### Obsolete Methods

- [`dataFromPropertyList(_:format:errorDescription:)`](datafrompropertylist(__format_errordescription_)~a84ad6.md) — This method is obsolete and will be deprecated soon. *(deprecated)*
