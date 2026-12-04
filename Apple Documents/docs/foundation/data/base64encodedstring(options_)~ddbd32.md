---
title: "base64EncodedString(options:)"
path: /documentation/foundation/data/base64encodedstring(options:)
url: https://developer.apple.com/documentation/foundation/data/base64encodedstring(options:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# base64EncodedString(options:)

*Instance Method*

Returns a Base-64 encoded string.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func base64EncodedString(options: Data.Base64EncodingOptions = []) -> String
```

## Parameters

- `options`: The options to use for the encoding. Default value is `[]`.

## Return Value

The Base-64 encoded string.

## See Also

### Base-64 Encoding

- [`base64EncodedData(options:)`](base64encodeddata(options_)~d43cfa.md) — Returns Base-64 encoded data.
- [`Data.Base64DecodingOptions`](base64decodingoptions.md) — Options to use when decoding data.
- [`Data.Base64EncodingOptions`](base64encodingoptions.md) — Options to use when encoding data.
