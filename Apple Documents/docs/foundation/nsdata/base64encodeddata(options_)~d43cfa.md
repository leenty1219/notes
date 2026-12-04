---
title: "base64EncodedData(options:)"
path: /documentation/foundation/nsdata/base64encodeddata(options:)
url: https://developer.apple.com/documentation/foundation/nsdata/base64encodeddata(options:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# base64EncodedData(options:)

*Instance Method*

Creates a Base64, UTF-8 encoded data object from the string using the given options.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func base64EncodedData(options: NSData.Base64EncodingOptions = []) -> Data
```

## Parameters

- `options`: A mask that specifies options for Base64 encoding the data. Possible values are given in [`NSData.Base64EncodingOptions`](base64encodingoptions.md).

## Return Value

A Base64, UTF-8 encoded data object.

## Discussion

By default, no line endings are inserted.

If you specify one of the line length options ([`lineLength64Characters`](base64encodingoptions/linelength64characters.md) or [`lineLength76Characters`](base64encodingoptions/linelength76characters.md)) but don’t specify the kind of line ending to insert, the default line ending is Carriage Return + Line Feed.

## See Also

### Encoding and Decoding Base64 Representations

- [`init(base64EncodedData:options:)`](init(base64encodeddata_options_)~4cda94.md) — Initializes a data object with the given Base64 encoded data.
- [`init(base64Encoding:)`](init(base64encoding_)~a0899a.md) — Initializes a data object initialized with the given Base64 encoded string. *(deprecated)*
- [`init(base64EncodedString:options:)`](init(base64encodedstring_options_)~3b9779.md) — Initializes a data object with the given Base64 encoded string.
- [`base64EncodedString(options:)`](base64encodedstring(options_)~ddbd32.md) — Creates a Base64 encoded string from the string using the given options.
- [`base64Encoding()`](base64encoding().md) — Initializes a Base64 encoded string from the string. *(deprecated)*
- [`NSData.Base64EncodingOptions`](base64encodingoptions.md) — Options for methods used to Base64 encode data.
- [`NSData.Base64DecodingOptions`](base64decodingoptions.md) — Options to modify the decoding algorithm used to decode Base64 encoded data.
