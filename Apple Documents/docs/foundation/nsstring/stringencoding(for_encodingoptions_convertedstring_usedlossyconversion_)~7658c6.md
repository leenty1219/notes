---
title: "stringEncoding(for:encodingOptions:convertedString:usedLossyConversion:)"
path: /documentation/foundation/nsstring/stringencoding(for:encodingoptions:convertedstring:usedlossyconversion:)
url: https://developer.apple.com/documentation/foundation/nsstring/stringencoding(for:encodingoptions:convertedstring:usedlossyconversion:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# stringEncoding(for:encodingOptions:convertedString:usedLossyConversion:)

*Type Method*

Returns the string encoding for the given data as detected by attempting to create a string according to the specified encoding options.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func stringEncoding(for data: Data, encodingOptions opts: [StringEncodingDetectionOptionsKey : Any]? = nil, convertedString string: AutoreleasingUnsafeMutablePointer<NSString?>?, usedLossyConversion: UnsafeMutablePointer<ObjCBool>?) -> UInt
```

## Parameters

- `data`: An `NSData` object containing bytes in an encoding to be determined.
- `opts`: Options to use when attempting to determine the string encoding. See `String Encoding Detection Options` for a full list of supported options.
- `string`: If a string encoding could be determined, upon return contains an `NSString` object constructed from data using the determined string encoding.
- `usedLossyConversion`: If a string encoding could be determined, upon return contains a `BOOL` value corresponding to whether lossy conversion was used.

## Return Value

An `NSStringEncoding` value, or `0` if a string encoding could not be determined.

## See Also

### Working with Encodings

- [`availableStringEncodings`](availablestringencodings.md) — Returns a zero-terminated list of the encodings string objects support in the application’s environment.
- [`defaultCStringEncoding`](defaultcstringencoding.md) — Returns the C-string encoding assumed for any method accepting a C string as an argument.
- [`localizedName(of:)`](localizedname(of_)~be5e7a.md) — Returns a human-readable string giving the name of a given encoding.
- [`canBeConverted(to:)`](canbeconverted(to_)~0a3eff.md) — Returns a Boolean value that indicates whether the receiver can be converted to a given encoding without loss of information.
- [`data(using:)`](data(using_)~5bccfb.md) — Returns an `NSData` object containing a representation of the receiver encoded using a given encoding.
- [`data(using:allowLossyConversion:)`](data(using_allowlossyconversion_)~5198f9.md) — Returns an `NSData` object containing a representation of the receiver encoded using a given encoding.
- [`description`](description.md)
- [`fastestEncoding`](fastestencoding.md) — The fastest encoding to which the receiver may be converted without loss of information.
- [`smallestEncoding`](smallestencoding.md) — The smallest encoding to which the receiver can be converted without loss of information.
- [`StringEncodingDetectionOptionsKey`](../stringencodingdetectionoptionskey.md)
- [NSString Handling Exception Names](../nsstring-handling-exception-names.md) — These constants define the names of exceptions raised if `NSString` cannot represent a string in a given encoding, or parse a string as a property list.
