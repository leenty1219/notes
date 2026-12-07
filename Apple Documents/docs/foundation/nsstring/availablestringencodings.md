---
title: "availableStringEncodings"
path: /documentation/foundation/nsstring/availablestringencodings
url: https://developer.apple.com/documentation/foundation/nsstring/availablestringencodings
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# availableStringEncodings

*Type Property*

Returns a zero-terminated list of the encodings string objects support in the application’s environment.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var availableStringEncodings: UnsafePointer<UInt> { get }
```

## Return Value

A zero-terminated list of the encodings string objects support in the application’s environment.

## Discussion

Among the more commonly used encodings are:

- [`NSASCIIStringEncoding`](../nsasciistringencoding.md)
- [`NSUnicodeStringEncoding`](../nsunicodestringencoding.md)
- [`NSISOLatin1StringEncoding`](../nsisolatin1stringencoding.md)
- [`NSISOLatin2StringEncoding`](../nsisolatin2stringencoding.md)
- [`NSSymbolStringEncoding`](../nssymbolstringencoding.md)

See the [`NSStringEncoding`](../nsstringencoding.md) type for a larger list and descriptions of many supported encodings. In addition to those encodings listed here, you can also use the encodings defined for CFString in Core Foundation; you just need to call the [`CFStringConvertEncodingToNSStringEncoding(_:)`](../../corefoundation/cfstringconvertencodingtonsstringencoding(__)~467bf8.md) function to convert them to a usable format.

## See Also

### Working with Encodings

- [`defaultCStringEncoding`](defaultcstringencoding.md) — Returns the C-string encoding assumed for any method accepting a C string as an argument.
- [`stringEncoding(for:encodingOptions:convertedString:usedLossyConversion:)`](stringencoding(for_encodingoptions_convertedstring_usedlossyconversion_)~7658c6.md) — Returns the string encoding for the given data as detected by attempting to create a string according to the specified encoding options.
- [`localizedName(of:)`](localizedname(of_)~be5e7a.md) — Returns a human-readable string giving the name of a given encoding.
- [`canBeConverted(to:)`](canbeconverted(to_)~0a3eff.md) — Returns a Boolean value that indicates whether the receiver can be converted to a given encoding without loss of information.
- [`data(using:)`](data(using_)~5bccfb.md) — Returns an `NSData` object containing a representation of the receiver encoded using a given encoding.
- [`data(using:allowLossyConversion:)`](data(using_allowlossyconversion_)~5198f9.md) — Returns an `NSData` object containing a representation of the receiver encoded using a given encoding.
- [`description`](description.md)
- [`fastestEncoding`](fastestencoding.md) — The fastest encoding to which the receiver may be converted without loss of information.
- [`smallestEncoding`](smallestencoding.md) — The smallest encoding to which the receiver can be converted without loss of information.
- [`StringEncodingDetectionOptionsKey`](../stringencodingdetectionoptionskey.md)
- [NSString Handling Exception Names](../nsstring-handling-exception-names.md) — These constants define the names of exceptions raised if `NSString` cannot represent a string in a given encoding, or parse a string as a property list.
