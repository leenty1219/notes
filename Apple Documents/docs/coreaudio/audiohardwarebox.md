---
title: "AudioHardwareBox"
path: /documentation/coreaudio/audiohardwarebox
url: https://developer.apple.com/documentation/coreaudio/audiohardwarebox
kind: class
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# AudioHardwareBox

*Class*

Instances of the AudioHardwareBox class encapsulate a single audio box, which is a container for other objects (typically device objects). A box publishes identifying information about itself and can be enabled or disabled. A box’s contents are only available to the system when the box is enabled.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
class AudioHardwareBox
```

## Topics

### Initializers

- [`init(id:)`](audiohardwarebox/init(id_)~9f294d.md)

### Instance Properties

- [`clocks`](audiohardwarebox/clocks.md) — An array of AudioHardwareClocks that represent all the clock objects that came out of the given box. Note that until a box is enabled, this list will be empty.
- [`devices`](audiohardwarebox/devices.md) — An array of AudioHardwareDevices that represent all the device objects that came out of the given box. Note that until a box is enabled, this list will be empty.
- [`enabled`](audiohardwarebox/enabled.md) — A Bool where a value of true indicates that the box’s contents are available to the system.
- [`hasAudio`](audiohardwarebox/hasaudio.md) — A Bool where a value of true indicates that the box supports audio.
- [`hasMIDI`](audiohardwarebox/hasmidi.md) — A Bool where a value of true indicates that the box supports MIDI.
- [`hasVideo`](audiohardwarebox/hasvideo.md) — A Bool where a value of true indicates that the box supports video.
- [`isProtected`](audiohardwarebox/isprotected.md) — A Bool where a value of true indicates that the box requires authentication to use.
- [`transportType`](audiohardwarebox/transporttype.md) — A UInt32 whose value indicates how the box is connected to the system. Constants for some of the values for this property can be found in the enum in the AudioDevice Constants section of AudioHardwareBase.h
- [`uid`](audiohardwarebox/uid.md) — A String that contains a persistent identifier for the box object. A box’s UID is persistent across boots. The content of the UID string is a black box and may contain information that is unique to a particular instance of an box’s hardw...

### Instance Methods

- [`disable()`](audiohardwarebox/disable().md) — Make the box’s contents unavailable to the system.
- [`enable()`](audiohardwarebox/enable().md) — Make the box’s contents available to the system.

## Relationships

### Inherits From

- [`AudioHardwareObject`](audiohardwareobject.md) — The audio HAL provides an abstraction through which applications can access audio hardware. To do this, the HAL provides a small set of audio objects that provide access to the various pieces of the system. Audio objects all have a set o...

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
