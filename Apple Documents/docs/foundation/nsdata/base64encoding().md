---
title: "base64Encoding()"
path: /documentation/foundation/nsdata/base64encoding()
url: https://developer.apple.com/documentation/foundation/nsdata/base64encoding()
kind: method
module: Foundation
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 4.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# base64Encoding()

*Instance Method*

Initializes a Base64 encoded string from the string.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 4.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func base64Encoding() -> String
```

## Return Value

A Base-64 encoded string.

## Discussion

This method is equivalent to calling [`base64EncodedString(options:)`](base64encodedstring(options_)~ddbd32.md) with no options specified.

### Special Considerations

Although this method was only introduced publicly for iOS 7, it has existed since iOS 4; you can use it if your application needs to target an operating system prior to iOS 7.

## See Also

### Encoding and Decoding Base64 Representations

- [`init(base64EncodedData:options:)`](init(base64encodeddata_options_)~4cda94.md) — Initializes a data object with the given Base64 encoded data.
- [`init(base64Encoding:)`](init(base64encoding_)~a0899a.md) — Initializes a data object initialized with the given Base64 encoded string. *(deprecated)*
- [`init(base64EncodedString:options:)`](init(base64encodedstring_options_)~3b9779.md) — Initializes a data object with the given Base64 encoded string.
- [`base64EncodedData(options:)`](base64encodeddata(options_)~d43cfa.md) — Creates a Base64, UTF-8 encoded data object from the string using the given options.
- [`base64EncodedString(options:)`](base64encodedstring(options_)~ddbd32.md) — Creates a Base64 encoded string from the string using the given options.
- [`NSData.Base64EncodingOptions`](base64encodingoptions.md) — Options for methods used to Base64 encode data.
- [`NSData.Base64DecodingOptions`](base64decodingoptions.md) — Options to modify the decoding algorithm used to decode Base64 encoded data.
