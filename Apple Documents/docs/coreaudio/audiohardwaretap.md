---
title: "AudioHardwareTap"
path: /documentation/coreaudio/audiohardwaretap
url: https://developer.apple.com/documentation/coreaudio/audiohardwaretap
kind: class
module: Core Audio
platforms: "macOS 15.0+"
---

# AudioHardwareTap

*Class*

Instances of the AudioHardwareTap class encapsulate a single audio tap, which can capture outgoing audio from a process or group of processes, and be used as an input stream source in an aggregate device.

**Availability:** macOS 15.0+

```swift
class AudioHardwareTap
```

## Topics

### Initializers

- [`init(id:)`](audiohardwaretap/init(id_)~9f294d.md)

### Instance Properties

- [`description`](audiohardwaretap/description.md) — The CATapDescription that describes the configuration of this tap.
- [`format`](audiohardwaretap/format.md) — An AudioStreamBasicDescription that describes the current data format for the tap. This is the format of the data that will be accessible in any aggregate device that contains the tap.
- [`uid`](audiohardwaretap/uid.md) — A String that contains a persistent identifier for the tap. A tap’s UID persists until the tap is destroyed.

### Instance Methods

- [`setDescription(_:)`](audiohardwaretap/setdescription(__)~c5a747.md) — Set the description property.

## Relationships

### Inherits From

- [`AudioHardwareObject`](audiohardwareobject.md) — The audio HAL provides an abstraction through which applications can access audio hardware. To do this, the HAL provides a small set of audio objects that provide access to the various pieces of the system. Audio objects all have a set o...

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
