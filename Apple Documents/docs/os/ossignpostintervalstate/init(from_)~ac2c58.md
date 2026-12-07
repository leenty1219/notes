---
title: "init(from:)"
path: /documentation/os/ossignpostintervalstate/init(from:)
url: https://developer.apple.com/documentation/os/ossignpostintervalstate/init(from:)
kind: init
module: os
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# init(from:)

*Initializer*

Decodes the interval state from the provided decoder.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
required init(from decoder: any Decoder) throws
```

## Parameters

- `decoder`: The decoder to read data from.

## Discussion

> **Important**
>
>  You don’t call this method directly. Instead, the object you’re using to decode the interval state, which must adopt the [`Decoder`](../../swift/decoder.md) protocol, calls it on your behalf as part of the serialization process.

The initializer throws an error if reading from the decoder fails, or if the decoder’s data is corrupt or invalid.
