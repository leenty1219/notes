---
title: "dataFromPropertyList(_:format:errorDescription:)"
path: /documentation/foundation/propertylistserialization/datafrompropertylist(_:format:errordescription:)
url: https://developer.apple.com/documentation/foundation/propertylistserialization/datafrompropertylist(_:format:errordescription:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# dataFromPropertyList(_:format:errorDescription:)

*Type Method*

This method is obsolete and will be deprecated soon.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
class func dataFromPropertyList(_ plist: Any, format: PropertyListSerialization.PropertyListFormat, errorDescription errorString: UnsafeMutablePointer<NSString?>?) -> Data?
```

## Parameters

- `plist`: A property list object.
- `format`: A property list format. For possible values, see [`PropertyListSerialization.PropertyListFormat`](propertylistformat.md).
- `errorString`: Upon return, if the conversion is successful, `errorString` is `nil`. If the conversion fails, upon return contains a string describing the nature of the error.

## Return Value

An `NSData` object containing `plist` in the format specified by `format`.

## Discussion

This method is obsolete and will be deprecated soon. Use [`data(fromPropertyList:format:options:)`](data(frompropertylist_format_options_)~f37f57.md) instead.

## See Also

### Related Documentation

- [`data(fromPropertyList:format:options:)`](data(frompropertylist_format_options_)~f37f57.md) — Returns an `NSData` object containing a given property list in a specified format.

### Obsolete Methods

- [`propertyListFromData(_:mutabilityOption:format:errorDescription:)`](propertylistfromdata(__mutabilityoption_format_errordescription_)~57b2ed.md) — This method is deprecated. Use [`data(fromPropertyList:format:options:)`](data(frompropertylist_format_options_)~f37f57.md) instead. *(deprecated)*
