---
title: "keyDecodingStrategy"
path: /documentation/foundation/jsondecoder/keydecodingstrategy-swift.property
url: https://developer.apple.com/documentation/foundation/jsondecoder/keydecodingstrategy-swift.property
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# keyDecodingStrategy

*Instance Property*

A value that determines how to decode a type’s coding keys from JSON keys.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var keyDecodingStrategy: JSONDecoder.KeyDecodingStrategy { get set }
```

## See Also

### Customizing Decoding

- [`JSONDecoder.KeyDecodingStrategy`](keydecodingstrategy-swift.enum.md) — The values that determine how to decode a type’s coding keys from JSON keys.
- [`userInfo`](userinfo.md) — A dictionary you use to customize the decoding process by providing contextual information.
- [`allowsJSON5`](allowsjson5.md) — Specifies that decoding supports the JSON5 syntax.
- [`assumesTopLevelDictionary`](assumestopleveldictionary.md) — Specifies that decoding assumes the top level of the JSON data is a dictionary, even if it doesn’t begin and end with braces.
