---
title: "decode(_:from:)"
path: /documentation/network/networkdecoder/decode(_:from:)
url: https://developer.apple.com/documentation/network/networkdecoder/decode(_:from:)
kind: method
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# decode(_:from:)

*Instance Method*

Decode a decodable object from Data

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func decode<T>(_ type: T.Type, from data: Data) throws -> T where T : Decodable
```

## Parameters

- `type`: The type to decode into.
- `data`: The data to use for decoding

## Return Value

An instance of type T or throws an error if unable to decode.
