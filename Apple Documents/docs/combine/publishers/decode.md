---
title: "Publishers.Decode"
path: /documentation/combine/publishers/decode
url: https://developer.apple.com/documentation/combine/publishers/decode
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.Decode

*Structure*

A publisher that decodes elements received from an upstream publisher, using a given decoder.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Decode<Upstream, Output, Coder> where Upstream : Publisher, Output : Decodable, Coder : TopLevelDecoder, Upstream.Output == Coder.Input
```

## Topics

### Creating a decode publisher

- [`init(upstream:decoder:)`](decode/init(upstream_decoder_)~7d2ebb.md) — Creates a publisher that decodes elements received from an upstream publisher, using a given decoder.

### Declaring supporting types

- [`Publishers.Output`](output.md) — A publisher that publishes elements specified by a range in the sequence of published elements.
- [`Publishers.Decode.Failure`](decode/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](decode/upstream.md)

## Relationships

### Conforms To

- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Encoding and decoding

- [`Publishers.Encode`](encode.md) — A publisher that encodes elements received from an upstream publisher, using a given encoder.
