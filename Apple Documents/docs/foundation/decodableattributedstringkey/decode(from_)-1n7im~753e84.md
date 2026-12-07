---
title: "decode(from:)"
path: /documentation/foundation/decodableattributedstringkey/decode(from:)-1n7im
url: https://developer.apple.com/documentation/foundation/decodableattributedstringkey/decode(from:)-1n7im
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# decode(from:)

*Type Method*

Decodes a Swift value from the provided decoder, using a default implementation.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func decode(from decoder: any Decoder) throws -> Self.Value
```

## Parameters

- `decoder`: The decoder to read data from.

## Return Value

The decoded value.

## Discussion

The default implementation calls down to the value’s [`init(from:)`](../../swift/decodable/init(from_)~ac2c58.md) method.

This method throws an error if reading from the decoder fails, or if the data read is corrupted or otherwise invalid.
