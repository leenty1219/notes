---
title: "NSString Handling Exception Names"
path: /documentation/foundation/nsstring-handling-exception-names
url: https://developer.apple.com/documentation/foundation/nsstring-handling-exception-names
kind: collectionGroup
module: Foundation
---

# NSString Handling Exception Names

*API Collection*

These constants define the names of exceptions raised if `NSString` cannot represent a string in a given encoding, or parse a string as a property list.

## Topics

### Constants

- [`characterConversionException`](nsexceptionname/characterconversionexception.md) — `NSString` raises an `NSCharacterConversionException` if a string cannot be represented in a file-system or string encoding.
- [`parseErrorException`](nsexceptionname/parseerrorexception.md) — `NSString` raises an `NSParseErrorException` if a string cannot be parsed as a property list.

## See Also

### Working with Encodings

- [`availableStringEncodings`](nsstring/availablestringencodings.md) — Returns a zero-terminated list of the encodings string objects support in the application’s environment.
- [`defaultCStringEncoding`](nsstring/defaultcstringencoding.md) — Returns the C-string encoding assumed for any method accepting a C string as an argument.
- [`stringEncoding(for:encodingOptions:convertedString:usedLossyConversion:)`](nsstring/stringencoding(for_encodingoptions_convertedstring_usedlossyconversion_)~7658c6.md) — Returns the string encoding for the given data as detected by attempting to create a string according to the specified encoding options.
- [`localizedName(of:)`](nsstring/localizedname(of_)~be5e7a.md) — Returns a human-readable string giving the name of a given encoding.
- [`canBeConverted(to:)`](nsstring/canbeconverted(to_)~0a3eff.md) — Returns a Boolean value that indicates whether the receiver can be converted to a given encoding without loss of information.
- [`data(using:)`](nsstring/data(using_)~5bccfb.md) — Returns an `NSData` object containing a representation of the receiver encoded using a given encoding.
- [`data(using:allowLossyConversion:)`](nsstring/data(using_allowlossyconversion_)~5198f9.md) — Returns an `NSData` object containing a representation of the receiver encoded using a given encoding.
- [`description`](nsstring/description.md)
- [`fastestEncoding`](nsstring/fastestencoding.md) — The fastest encoding to which the receiver may be converted without loss of information.
- [`smallestEncoding`](nsstring/smallestencoding.md) — The smallest encoding to which the receiver can be converted without loss of information.
- [`StringEncodingDetectionOptionsKey`](stringencodingdetectionoptionskey.md)
