---
title: "init(from:)"
path: /documentation/coreml/mlshapedarray/init(from:)
url: https://developer.apple.com/documentation/coreml/mlshapedarray/init(from:)
kind: init
module: Core ML
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(from:)

*Initializer*

Creates a shaped array from a decoder.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(from decoder: any Decoder) throws
```

## Parameters

- `decoder`: The decoder to read data from.

## Discussion

This initializer throws an error if reading from the decoder fails, or if the data read is corrupted or otherwise invalid.

## See Also

### Encoding and decoding

- [`encode(to:)`](encode(to_)~8c7f99.md) — Encode a shaped array.
