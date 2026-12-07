---
title: "smallestEncoding"
path: /documentation/foundation/nsstring/smallestencoding
url: https://developer.apple.com/documentation/foundation/nsstring/smallestencoding
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# smallestEncoding

*Instance Property*

The smallest encoding to which the receiver can be converted without loss of information.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var smallestEncoding: UInt { get }
```

## Discussion

This encoding may not be the fastest for accessing characters, but is space-efficient. This property may take some time to access.

## See Also

### Related Documentation

- [`getCharacters(_:range:)`](getcharacters(__range_)~2e67f0.md) — Copies characters from a given range in the receiver into a given buffer.

### Working with Encodings

- [`availableStringEncodings`](availablestringencodings.md) — Returns a zero-terminated list of the encodings string objects support in the application’s environment.
- [`defaultCStringEncoding`](defaultcstringencoding.md) — Returns the C-string encoding assumed for any method accepting a C string as an argument.
- [`stringEncoding(for:encodingOptions:convertedString:usedLossyConversion:)`](stringencoding(for_encodingoptions_convertedstring_usedlossyconversion_)~7658c6.md) — Returns the string encoding for the given data as detected by attempting to create a string according to the specified encoding options.
- [`localizedName(of:)`](localizedname(of_)~be5e7a.md) — Returns a human-readable string giving the name of a given encoding.
- [`canBeConverted(to:)`](canbeconverted(to_)~0a3eff.md) — Returns a Boolean value that indicates whether the receiver can be converted to a given encoding without loss of information.
- [`data(using:)`](data(using_)~5bccfb.md) — Returns an `NSData` object containing a representation of the receiver encoded using a given encoding.
- [`data(using:allowLossyConversion:)`](data(using_allowlossyconversion_)~5198f9.md) — Returns an `NSData` object containing a representation of the receiver encoded using a given encoding.
- [`description`](description.md)
- [`fastestEncoding`](fastestencoding.md) — The fastest encoding to which the receiver may be converted without loss of information.
- [`StringEncodingDetectionOptionsKey`](../stringencodingdetectionoptionskey.md)
- [NSString Handling Exception Names](../nsstring-handling-exception-names.md) — These constants define the names of exceptions raised if `NSString` cannot represent a string in a given encoding, or parse a string as a property list.
