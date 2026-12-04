---
title: "JSONDecoder.KeyDecodingStrategy"
path: /documentation/foundation/jsondecoder/keydecodingstrategy-swift.enum
url: https://developer.apple.com/documentation/foundation/jsondecoder/keydecodingstrategy-swift.enum
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# JSONDecoder.KeyDecodingStrategy

*Enumeration*

The values that determine how to decode a type’s coding keys from JSON keys.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum KeyDecodingStrategy
```

## Overview

> **Note**
>
>  Key decoding strategies other than [`JSONDecoder.KeyDecodingStrategy.useDefaultKeys`](keydecodingstrategy-swift.enum/usedefaultkeys.md) may have a noticeable performance cost because those strategies may inspect and transform each key.

## Topics

### Built-in Decoding

- [`JSONDecoder.KeyDecodingStrategy.convertFromSnakeCase`](keydecodingstrategy-swift.enum/convertfromsnakecase.md) — A key decoding strategy that converts snake-case keys to camel-case keys.
- [`JSONDecoder.KeyDecodingStrategy.useDefaultKeys`](keydecodingstrategy-swift.enum/usedefaultkeys.md) — A key decoding strategy that doesn’t change key names during decoding.

### Custom Decoding

- [`JSONDecoder.KeyDecodingStrategy.custom(_:)`](keydecodingstrategy-swift.enum/custom(__)~a275fd.md) — A key decoding strategy defined by the closure you supply.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Customizing Decoding

- [`keyDecodingStrategy`](keydecodingstrategy-swift.property.md) — A value that determines how to decode a type’s coding keys from JSON keys.
- [`userInfo`](userinfo.md) — A dictionary you use to customize the decoding process by providing contextual information.
- [`allowsJSON5`](allowsjson5.md) — Specifies that decoding supports the JSON5 syntax.
- [`assumesTopLevelDictionary`](assumestopleveldictionary.md) — Specifies that decoding assumes the top level of the JSON data is a dictionary, even if it doesn’t begin and end with braces.
