---
title: "init(from:)"
path: /documentation/combine/subscribers/demand/init(from:)
url: https://developer.apple.com/documentation/combine/subscribers/demand/init(from:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(from:)

*Initializer*

Creates a demand instance from a decoder.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(from decoder: any Decoder) throws
```

## Parameters

- `decoder`: The decoder of a previously-encoded [`Subscribers.Demand`](../demand.md) instance.

## See Also

### Encoding and decoding

- [`encode(to:)`](encode(to_)~8c7f99.md) — Encodes the demand to the provide encoder.
