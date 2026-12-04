---
title: "UnsafeMutableAudioBufferListPointer"
path: /documentation/coreaudio/unsafemutableaudiobufferlistpointer
url: https://developer.apple.com/documentation/coreaudio/unsafemutableaudiobufferlistpointer
kind: struct
module: Core Audio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# UnsafeMutableAudioBufferListPointer

*Structure*

A wrapper for a pointer to an `AudioBufferList`.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct UnsafeMutableAudioBufferListPointer
```

## Overview

Like `UnsafeMutablePointer`, this type provides no automated memory management and the user must therefore take care to allocate and free memory appropriately.

## Topics

### Initializers

- [`init(_:)`](unsafemutableaudiobufferlistpointer/init(__)-4a7c5~1b86e8.md) — Construct from an `AudioBufferList` pointer.
- [`init(_:)`](unsafemutableaudiobufferlistpointer/init(__)-6qwfh~ff628b.md) — Construct from an `AudioBufferList` pointer.

### Instance Properties

- [`count`](unsafemutableaudiobufferlistpointer/count.md) — The number of `AudioBuffer`s in the `AudioBufferList` (`mNumberBuffers`).
- [`unsafeMutablePointer`](unsafemutableaudiobufferlistpointer/unsafemutablepointer.md) — The pointer to the wrapped `AudioBufferList`.
- [`unsafePointer`](unsafemutableaudiobufferlistpointer/unsafepointer.md) — The pointer to the wrapped `AudioBufferList`.

### Default Implementations

- [MutableCollection Implementations](unsafemutableaudiobufferlistpointer/mutablecollection-implementations.md)
- [RandomAccessCollection Implementations](unsafemutableaudiobufferlistpointer/randomaccesscollection-implementations.md)

## Relationships

### Conforms To

- [`BidirectionalCollection`](../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`MutableCollection`](../swift/mutablecollection.md) — A collection that supports subscript assignment.
- [`RandomAccessCollection`](../swift/randomaccesscollection.md) — A collection that supports efficient random-access index traversal.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Structures

- [`AudioHardwareIOProcStreamUsage`](audiohardwareioprocstreamusage.md) — This structure describes which streams a given AudioDeviceIOProc will use. It is used in conjunction with kAudioDevicePropertyIOProcStreamUsage.
- [`AudioObjectPropertyAddress`](audioobjectpropertyaddress.md) — An AudioObjectPropertyAddress collects the three parts that identify a specific property together in a struct for easy transmission.
- [`AudioStreamRangedDescription`](audiostreamrangeddescription.md) — This structure allows a specific sample rate range to be associated with an AudioStreamBasicDescription that specifies its sample rate as kAudioStreamAnyRate.
