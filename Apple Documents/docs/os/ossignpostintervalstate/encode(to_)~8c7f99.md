---
title: "encode(to:)"
path: /documentation/os/ossignpostintervalstate/encode(to:)
url: https://developer.apple.com/documentation/os/ossignpostintervalstate/encode(to:)
kind: method
module: os
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# encode(to:)

*Instance Method*

Encodes the interval state into the provided encoder.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
func encode(to encoder: any Encoder) throws
```

## Parameters

- `encoder`: The encoder to write data to.

## Discussion

> **Important**
>
>  You don’t call this method directly. Instead, the object you’re using to encode the interval state, which must adopt the [`Encoder`](../../swift/encoder.md) protocol, calls it on your behalf as part of the serialization process.

The method throws an error if the interval state is invalid for the specified encoder’s format.
