---
title: "AudioBufferList"
path: /documentation/coreaudiotypes/audiobufferlist
url: https://developer.apple.com/documentation/coreaudiotypes/audiobufferlist
kind: struct
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# AudioBufferList

*Structure*

A structure that stores a variable-length array of audio buffers.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
struct AudioBufferList
```

## Topics

### Creating a Buffer List

- [`init()`](audiobufferlist/init().md) — Creates an empty audio buffer list.
- [`init(mNumberBuffers:mBuffers:)`](audiobufferlist/init(mnumberbuffers_mbuffers_)~296617.md) — Creates an audio buffer list with audio buffers.

### Accessing the Data

- [`mNumberBuffers`](audiobufferlist/mnumberbuffers.md) — The number of audio buffers in the list.
- [`mBuffers`](audiobufferlist/mbuffers.md) — A variable-length array of audio buffers.

### Type Methods

- [`allocate(maximumBuffers:)`](audiobufferlist/allocate(maximumbuffers_)~b237c1.md) — Allocate an `AudioBufferList` with a capacity for the specified number of `AudioBuffer`s.
- [`sizeInBytes(maximumBuffers:)`](audiobufferlist/sizeinbytes(maximumbuffers_)~13737e.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

## See Also

### Buffers

- [`AudioBuffer`](audiobuffer.md) — A structure that holds a buffer of audio data.
