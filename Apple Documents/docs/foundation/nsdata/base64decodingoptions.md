---
title: "NSData.Base64DecodingOptions"
path: /documentation/foundation/nsdata/base64decodingoptions
url: https://developer.apple.com/documentation/foundation/nsdata/base64decodingoptions
kind: struct
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSData.Base64DecodingOptions

*Structure*

Options to modify the decoding algorithm used to decode Base64 encoded data.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Base64DecodingOptions
```

## Topics

### Initializers

- [`init(rawValue:)`](base64decodingoptions/init(rawvalue_)~856649.md)

### Constants

- [`ignoreUnknownCharacters`](base64decodingoptions/ignoreunknowncharacters.md) — Modify the decoding algorithm so that it ignores unknown non-Base-64 bytes, including line ending characters.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Encoding and Decoding Base64 Representations

- [`init(base64EncodedData:options:)`](init(base64encodeddata_options_)~4cda94.md) — Initializes a data object with the given Base64 encoded data.
- [`init(base64Encoding:)`](init(base64encoding_)~a0899a.md) — Initializes a data object initialized with the given Base64 encoded string. *(deprecated)*
- [`init(base64EncodedString:options:)`](init(base64encodedstring_options_)~3b9779.md) — Initializes a data object with the given Base64 encoded string.
- [`base64EncodedData(options:)`](base64encodeddata(options_)~d43cfa.md) — Creates a Base64, UTF-8 encoded data object from the string using the given options.
- [`base64EncodedString(options:)`](base64encodedstring(options_)~ddbd32.md) — Creates a Base64 encoded string from the string using the given options.
- [`base64Encoding()`](base64encoding().md) — Initializes a Base64 encoded string from the string. *(deprecated)*
- [`NSData.Base64EncodingOptions`](base64encodingoptions.md) — Options for methods used to Base64 encode data.
