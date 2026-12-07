---
title: "encode(_:to:)"
path: /documentation/foundation/encodableattributedstringkey/encode(_:to:)-16dss
url: https://developer.apple.com/documentation/foundation/encodableattributedstringkey/encode(_:to:)-16dss
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# encode(_:to:)

*Type Method*

Encodes an Objective-C value to the provided encoder, using a default implementation.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func encode(_ value: Self.Value, to encoder: any Encoder) throws
```

## Parameters

- `value`: The value to encode.
- `encoder`: The encoder to write data to.

## Discussion

The default implementation uses an [`NSKeyedArchiver`](../nskeyedarchiver.md) on the object, then calls [`encode(to:)`](../../swift/encodable/encode(to_)~8c7f99.md) on the resulting data.

This method throws an error if writing to the encoder fails.
