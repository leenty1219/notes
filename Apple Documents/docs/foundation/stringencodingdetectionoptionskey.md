---
title: "StringEncodingDetectionOptionsKey"
path: /documentation/foundation/stringencodingdetectionoptionskey
url: https://developer.apple.com/documentation/foundation/stringencodingdetectionoptionskey
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# StringEncodingDetectionOptionsKey

*Structure*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct StringEncodingDetectionOptionsKey
```

## Topics

### Type Properties

- [`allowLossyKey`](stringencodingdetectionoptionskey/allowlossykey.md)
- [`disallowedEncodingsKey`](stringencodingdetectionoptionskey/disallowedencodingskey.md)
- [`fromWindowsKey`](stringencodingdetectionoptionskey/fromwindowskey.md)
- [`likelyLanguageKey`](stringencodingdetectionoptionskey/likelylanguagekey.md)
- [`lossySubstitutionKey`](stringencodingdetectionoptionskey/lossysubstitutionkey.md)
- [`suggestedEncodingsKey`](stringencodingdetectionoptionskey/suggestedencodingskey.md)
- [`useOnlySuggestedEncodingsKey`](stringencodingdetectionoptionskey/useonlysuggestedencodingskey.md)

### Initializers

- [`init(rawValue:)`](stringencodingdetectionoptionskey/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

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
- [NSString Handling Exception Names](nsstring-handling-exception-names.md) — These constants define the names of exceptions raised if `NSString` cannot represent a string in a given encoding, or parse a string as a property list.
