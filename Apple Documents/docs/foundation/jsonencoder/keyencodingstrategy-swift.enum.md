---
title: "JSONEncoder.KeyEncodingStrategy"
path: /documentation/foundation/jsonencoder/keyencodingstrategy-swift.enum
url: https://developer.apple.com/documentation/foundation/jsonencoder/keyencodingstrategy-swift.enum
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# JSONEncoder.KeyEncodingStrategy

*Enumeration*

The values that determine how to encode a type’s coding keys as JSON keys.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum KeyEncodingStrategy
```

## Overview

> **Note**
>
>  Key encoding strategies other than [`JSONEncoder.KeyEncodingStrategy.useDefaultKeys`](keyencodingstrategy-swift.enum/usedefaultkeys.md) may have a noticeable performance cost because those strategies may inspect and transform each key.

## Topics

### Built-in Encoding

- [`JSONEncoder.KeyEncodingStrategy.convertToSnakeCase`](keyencodingstrategy-swift.enum/converttosnakecase.md) — A key encoding strategy that converts camel-case keys to snake-case keys.
- [`JSONEncoder.KeyEncodingStrategy.useDefaultKeys`](keyencodingstrategy-swift.enum/usedefaultkeys.md) — A key encoding strategy that doesn’t change key names during encoding.

### Custom Encoding

- [`JSONEncoder.KeyEncodingStrategy.custom(_:)`](keyencodingstrategy-swift.enum/custom(__)~a275fd.md) — A key encoding strategy defined by the closure you supply.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Customizing Encoding

- [`outputFormatting`](outputformatting-swift.property.md) — A value that determines the readability, size, and element order of the encoded JSON object.
- [`JSONEncoder.OutputFormatting`](outputformatting-swift.struct.md) — The output formatting options that determine the readability, size, and element order of an encoded JSON object.
- [`keyEncodingStrategy`](keyencodingstrategy-swift.property.md) — A value that determines how to encode a  type’s coding keys as JSON keys.
- [`userInfo`](userinfo.md) — A dictionary you use to customize the encoding process by providing contextual information.
