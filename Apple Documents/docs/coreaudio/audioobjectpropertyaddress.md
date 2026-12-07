---
title: "AudioObjectPropertyAddress"
path: /documentation/coreaudio/audioobjectpropertyaddress
url: https://developer.apple.com/documentation/coreaudio/audioobjectpropertyaddress
kind: struct
module: Core Audio
platforms: "Mac Catalyst, macOS"
---

# AudioObjectPropertyAddress

*Structure*

An AudioObjectPropertyAddress collects the three parts that identify a specific property together in a struct for easy transmission.

**Availability:** Mac Catalyst, macOS

```swift
struct AudioObjectPropertyAddress
```

## Overview

- term: `mSelector`: The AudioObjectPropertySelector for the property.
- term: `mScope`: The AudioObjectPropertyScope for the property.
- term: `mElement`: The AudioObjectPropertyElement for the property.

## Topics

### Initializers

- [`init()`](audioobjectpropertyaddress/init().md)
- [`init(mSelector:mScope:mElement:)`](audioobjectpropertyaddress/init(mselector_mscope_melement_)~54aada.md)

### Instance Properties

- [`mElement`](audioobjectpropertyaddress/melement.md)
- [`mScope`](audioobjectpropertyaddress/mscope.md)
- [`mSelector`](audioobjectpropertyaddress/mselector.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Structures

- [`AudioHardwareIOProcStreamUsage`](audiohardwareioprocstreamusage.md) — This structure describes which streams a given AudioDeviceIOProc will use. It is used in conjunction with kAudioDevicePropertyIOProcStreamUsage.
- [`AudioStreamRangedDescription`](audiostreamrangeddescription.md) — This structure allows a specific sample rate range to be associated with an AudioStreamBasicDescription that specifies its sample rate as kAudioStreamAnyRate.
- [`UnsafeMutableAudioBufferListPointer`](unsafemutableaudiobufferlistpointer.md) — A wrapper for a pointer to an `AudioBufferList`.
