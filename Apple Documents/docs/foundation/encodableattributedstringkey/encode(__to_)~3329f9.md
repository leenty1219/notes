---
title: "encode(_:to:)"
path: /documentation/foundation/encodableattributedstringkey/encode(_:to:)
url: https://developer.apple.com/documentation/foundation/encodableattributedstringkey/encode(_:to:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# encode(_:to:)

*Type Method*

Encodes a value to the provided encoder.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func encode(_ value: Self.Value, to encoder: any Encoder) throws
```

## Parameters

- `value`: The value to encode.
- `encoder`: The encoder to write data to.

## Discussion

This method throws an error if writing to the encoder fails.

## Default Implementations

### EncodableAttributedStringKey Implementations

- [`encode(_:to:)`](encode(__to_)-16dss~e8bf98.md) — Encodes an Objective-C value to the provided encoder, using a default implementation.
- [`encode(_:to:)`](encode(__to_)-47oas~f0d47c.md)
