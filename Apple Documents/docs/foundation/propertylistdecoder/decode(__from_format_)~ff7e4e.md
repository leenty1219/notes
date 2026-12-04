---
title: "decode(_:from:format:)"
path: /documentation/foundation/propertylistdecoder/decode(_:from:format:)
url: https://developer.apple.com/documentation/foundation/propertylistdecoder/decode(_:from:format:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decode(_:from:format:)

*Instance Method*

Returns a value of the specified type by decoding a property list using the supplied format.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func decode<T>(_ type: T.Type, from data: Data, format: inout PropertyListDecoder.PropertyListFormat) throws -> T where T : Decodable
```

## Discussion

If the data is not a valid property list, this method throws the [`DecodingError.dataCorrupted(_:)`](../../swift/decodingerror/datacorrupted(__)~df18e0.md) error. If a value within the property list fails to decode, this method throws the corresponding error.

## See Also

### Customizing Decoding

- [`userInfo`](userinfo.md) — A dictionary you use to customize decoding by providing contextual information.
