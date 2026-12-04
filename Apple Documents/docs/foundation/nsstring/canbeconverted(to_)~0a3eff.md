---
title: "canBeConverted(to:)"
path: /documentation/foundation/nsstring/canbeconverted(to:)
url: https://developer.apple.com/documentation/foundation/nsstring/canbeconverted(to:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# canBeConverted(to:)

*Instance Method*

Returns a Boolean value that indicates whether the receiver can be converted to a given encoding without loss of information.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func canBeConverted(to encoding: UInt) -> Bool
```

## Parameters

- `encoding`: A string encoding. For possible values, see [`NSStringEncoding`](../nsstringencoding.md).

## Return Value

[`true`](../../swift/true.md) if the receiver can be converted to `encoding` without loss of information. Returns [`false`](../../swift/false.md) if characters would have to be changed or deleted in the process of changing encodings.

## Discussion

If you plan to actually convert a string, the `dataUsingEncoding:...` methods return `nil` on failure, so you can avoid the overhead of invoking this method yourself by simply trying to convert the string.

## See Also

### Working with Encodings

- [`availableStringEncodings`](availablestringencodings.md) — Returns a zero-terminated list of the encodings string objects support in the application’s environment.
- [`defaultCStringEncoding`](defaultcstringencoding.md) — Returns the C-string encoding assumed for any method accepting a C string as an argument.
- [`stringEncoding(for:encodingOptions:convertedString:usedLossyConversion:)`](stringencoding(for_encodingoptions_convertedstring_usedlossyconversion_)~7658c6.md) — Returns the string encoding for the given data as detected by attempting to create a string according to the specified encoding options.
- [`localizedName(of:)`](localizedname(of_)~be5e7a.md) — Returns a human-readable string giving the name of a given encoding.
- [`data(using:)`](data(using_)~5bccfb.md) — Returns an `NSData` object containing a representation of the receiver encoded using a given encoding.
- [`data(using:allowLossyConversion:)`](data(using_allowlossyconversion_)~5198f9.md) — Returns an `NSData` object containing a representation of the receiver encoded using a given encoding.
- [`description`](description.md)
- [`fastestEncoding`](fastestencoding.md) — The fastest encoding to which the receiver may be converted without loss of information.
- [`smallestEncoding`](smallestencoding.md) — The smallest encoding to which the receiver can be converted without loss of information.
- [`StringEncodingDetectionOptionsKey`](../stringencodingdetectionoptionskey.md)
- [NSString Handling Exception Names](../nsstring-handling-exception-names.md) — These constants define the names of exceptions raised if `NSString` cannot represent a string in a given encoding, or parse a string as a property list.
