---
title: "Record.Recording"
path: /documentation/combine/record/recording-swift.struct
url: https://developer.apple.com/documentation/combine/record/recording-swift.struct
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Record.Recording

*Structure*

A recorded sequence of outputs, followed by a completion value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Recording
```

## Topics

### Creating a recording

- [`init()`](recording-swift.struct/init().md) — Set up a recording in a state ready to receive output.
- [`init(output:completion:)`](recording-swift.struct/init(output_completion_)~6f2863.md) — Set up a complete recording with the specified output and completion.

### Receiving elements

- [`receive(_:)`](recording-swift.struct/receive(__)~3c79b9.md) — Add an output to the recording.

### Receiving life cycle events

- [`receive(completion:)`](recording-swift.struct/receive(completion_)~1fb3fb.md) — Add a completion to the recording.

### Encoding

- [`encode(into:)`](recording-swift.struct/encode(into_)~a59546.md)

### Inspecting publisher properties

- [`output`](recording-swift.struct/output.md) — The output which will be sent to a `Subscriber`.
- [`completion`](recording-swift.struct/completion.md) — The completion which will be sent to a `Subscriber`.

### Declaring supporting types

- [`Record.Recording.Input`](recording-swift.struct/input.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.

## See Also

### Inspecting publisher properties

- [`recording`](recording-swift.property.md) — The recorded output and completion.
