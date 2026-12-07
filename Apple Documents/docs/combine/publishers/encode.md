---
title: "Publishers.Encode"
path: /documentation/combine/publishers/encode
url: https://developer.apple.com/documentation/combine/publishers/encode
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.Encode

*Structure*

A publisher that encodes elements received from an upstream publisher, using a given encoder.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Encode<Upstream, Coder> where Upstream : Publisher, Coder : TopLevelEncoder, Upstream.Output : Encodable
```

## Topics

### Creating a encode publisher

- [`init(upstream:encoder:)`](encode/init(upstream_encoder_)~6b3284.md) — Creates a publisher that decodes elements received from an upstream publisher, using a given decoder.

### Declaring supporting types

- [`Publishers.Encode.Output`](encode/output.md) — The kind of values published by this publisher.
- [`Publishers.Encode.Failure`](encode/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](encode/upstream.md)

## Relationships

### Conforms To

- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Encoding and decoding

- [`Publishers.Decode`](decode.md) — A publisher that decodes elements received from an upstream publisher, using a given decoder.
