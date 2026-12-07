---
title: "JSONDecoder"
path: /documentation/foundation/jsondecoder
url: https://developer.apple.com/documentation/foundation/jsondecoder
kind: class
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# JSONDecoder

*Class*

An object that decodes instances of a data type from JSON objects.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class JSONDecoder
```

## Overview

The example below shows how to decode an instance of a simple `GroceryProduct` type from a JSON object. The type adopts [`Codable`](../swift/codable.md) so that it’s decodable using a [`JSONDecoder`](jsondecoder.md) instance.

```swift
struct GroceryProduct: Codable {
    var name: String
    var points: Int
    var description: String?
}

let json = """
{
    "name": "Durian",
    "points": 600,
    "description": "A fruit with a distinctive scent."
}
""".data(using: .utf8)!

let decoder = JSONDecoder()
let product = try decoder.decode(GroceryProduct.self, from: json)

print(product.name) // Prints "Durian"
```

## Topics

### Creating a Decoder

- [`init()`](jsondecoder/init().md) — Creates a new, reusable JSON decoder with the default formatting settings and decoding strategies.

### Decoding

- [`decode(_:from:)`](jsondecoder/decode(__from_)~4b90f4.md) — Returns a value of the type you specify, decoded from a JSON object.

### Customizing Decoding

- [`keyDecodingStrategy`](jsondecoder/keydecodingstrategy-swift.property.md) — A value that determines how to decode a type’s coding keys from JSON keys.
- [`JSONDecoder.KeyDecodingStrategy`](jsondecoder/keydecodingstrategy-swift.enum.md) — The values that determine how to decode a type’s coding keys from JSON keys.
- [`userInfo`](jsondecoder/userinfo.md) — A dictionary you use to customize the decoding process by providing contextual information.
- [`allowsJSON5`](jsondecoder/allowsjson5.md) — Specifies that decoding supports the JSON5 syntax.
- [`assumesTopLevelDictionary`](jsondecoder/assumestopleveldictionary.md) — Specifies that decoding assumes the top level of the JSON data is a dictionary, even if it doesn’t begin and end with braces.

### Decoding Dates

- [`dateDecodingStrategy`](jsondecoder/datedecodingstrategy-swift.property.md) — The strategy used when decoding dates from part of a JSON object.
- [`JSONDecoder.DateDecodingStrategy`](jsondecoder/datedecodingstrategy-swift.enum.md) — The strategies available for formatting dates when decoding them from JSON.

### Decoding Raw Data

- [`dataDecodingStrategy`](jsondecoder/datadecodingstrategy-swift.property.md) — The strategy that a decoder uses to decode raw data.
- [`JSONDecoder.DataDecodingStrategy`](jsondecoder/datadecodingstrategy-swift.enum.md) — The strategies for decoding raw data.

### Decoding Exceptional Numbers

- [`nonConformingFloatDecodingStrategy`](jsondecoder/nonconformingfloatdecodingstrategy-swift.property.md) — The strategy used by a decoder when it encounters exceptional floating-point values.
- [`JSONDecoder.NonConformingFloatDecodingStrategy`](jsondecoder/nonconformingfloatdecodingstrategy-swift.enum.md) — The strategies for encoding nonconforming floating-point numbers, also known as IEEE 754 exceptional values.

### Instance Methods

- [`decode(_:from:configuration:)`](jsondecoder/decode(__from_configuration_)-22lge~6c8e9a.md)
- [`decode(_:from:configuration:)`](jsondecoder/decode(__from_configuration_)-xsq1~a8d1d8.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`NetworkDecoder`](../network/networkdecoder.md) — A type that conforms to the NetworkEncoder protocol can decode data to an Encodable object
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TopLevelDecoder`](../combine/topleveldecoder.md) — A type that defines methods for decoding.

## See Also

### JSON

- [Using JSON with custom types](using-json-with-custom-types.md) — Encode and decode JSON data, regardless of its structure, using Swift’s JSON support.
- [`JSONEncoder`](jsonencoder.md) — An object that encodes instances of a data type as JSON objects.
- [`JSONSerialization`](jsonserialization.md) — An object that converts between JSON and the equivalent Foundation objects.
