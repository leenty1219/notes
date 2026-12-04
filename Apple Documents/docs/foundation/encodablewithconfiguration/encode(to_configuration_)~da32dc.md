---
title: "encode(to:configuration:)"
path: /documentation/foundation/encodablewithconfiguration/encode(to:configuration:)
url: https://developer.apple.com/documentation/foundation/encodablewithconfiguration/encode(to:configuration:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# encode(to:configuration:)

*Instance Method*

Encodes the value into the specified encoder with help from the provided configuration.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func encode(to encoder: any Encoder, configuration: Self.EncodingConfiguration) throws
```

## Parameters

- `encoder`: The encoder to write data to.
- `configuration`: An encoding configuration instance that provides additional information necessary for encoding.
