---
title: "Record"
path: /documentation/combine/record
url: https://developer.apple.com/documentation/combine/record
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Record

*Structure*

A publisher that allows for recording a series of inputs and a completion, for later playback to each subscriber.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Record<Output, Failure> where Failure : Error
```

## Topics

### Creating a record publisher

- [`init(output:completion:)`](record/init(output_completion_)~6f2863.md) — Creates a record publisher to publish the provided elements, followed by the provided completion value.
- [`init(record:)`](record/init(record_)~556813.md) — Creates a publisher to interactively record a series of outputs and a completion.
- [`init(recording:)`](record/init(recording_)~e76988.md) — Creates a record publisher from an existing recording.

### Inspecting publisher properties

- [`recording`](record/recording-swift.property.md) — The recorded output and completion.
- [`Record.Recording`](record/recording-swift.struct.md) — A recorded sequence of outputs, followed by a completion value.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Publisher`](publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Convenience Publishers

- [`Future`](future.md) — A publisher that eventually produces a single value and then finishes or fails.
- [`Just`](just.md) — A publisher that emits an output to each subscriber just once, and then finishes.
- [`Deferred`](deferred.md) — A publisher that awaits subscription before running the supplied closure to create a publisher for the new subscriber.
- [`Empty`](empty.md) — A publisher that never publishes any values, and optionally finishes immediately.
- [`Fail`](fail.md) — A publisher that immediately terminates with the specified error.
