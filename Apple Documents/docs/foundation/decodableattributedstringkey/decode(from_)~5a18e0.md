---
title: "decode(from:)"
path: /documentation/foundation/decodableattributedstringkey/decode(from:)
url: https://developer.apple.com/documentation/foundation/decodableattributedstringkey/decode(from:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# decode(from:)

*Type Method*

Decodes a value from the provided decoder.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func decode(from decoder: any Decoder) throws -> Self.Value
```

## Parameters

- `decoder`: The decoder to read data from.

## Return Value

The decoded value.

## Discussion

This method throws an error if reading from the decoder fails, or if the data read is corrupted or otherwise invalid.

## Default Implementations

### DecodableAttributedStringKey Implementations

- [`decode(from:)`](decode(from_)-1n7im~753e84.md) — Decodes a Swift value from the provided decoder, using a default implementation.
- [`decode(from:)`](decode(from_)-3yywq~1a04f7.md) — Decodes an Objective-C value from the provided decoder, using a default implementation.
