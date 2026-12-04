---
title: "encode(_:)"
path: /documentation/network/networkencoder/encode(_:)
url: https://developer.apple.com/documentation/network/networkencoder/encode(_:)
kind: method
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# encode(_:)

*Instance Method*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func encode<T>(_ value: T) throws -> Data where T : Encodable
```

## Parameters

- `value`: An encodable value to encode

## Return Value

Encoded data or throws an error if unable to encode
