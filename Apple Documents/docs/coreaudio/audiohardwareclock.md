---
title: "AudioHardwareClock"
path: /documentation/coreaudio/audiohardwareclock
url: https://developer.apple.com/documentation/coreaudio/audiohardwareclock
kind: class
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# AudioHardwareClock

*Class*

Instances of the AudioHardwareClock class encapsulate individual audio clocks. All audio devices inherit from the audio clock class, which provides several base properties and contains a list of control objects. Clock objects can be used as a time source when run in an aggregate device, but contain no IO streams.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
class AudioHardwareClock
```

## Topics

### Initializers

- [`init(id:)`](audiohardwareclock/init(id_)~9f294d.md)

### Instance Properties

- [`availableNominalSampleRates`](audiohardwareclock/availablenominalsamplerates.md) — An array of AudioValueRange structs that indicates the valid ranges for the nominal sample rate of the device.
- [`clockDomain`](audiohardwareclock/clockdomain.md) — A UInt32 whose value indicates the clock domain to which this object belongs. Clocks and devices that have the same value for this property are able to be synchronized in hardware.
- [`controls`](audiohardwareclock/controls.md) — An array of AudioHardwareControls that represent the controls of the device.
- [`inputLatency`](audiohardwareclock/inputlatency.md) — An Int containing the number of frames of input latency in the clock.
- [`isAlive`](audiohardwareclock/isalive.md) — A Bool where a value of true indicates the device is ready and available and false indicates the device is unusable and will most likely go away shortly.
- [`isRunning`](audiohardwareclock/isrunning.md) — A Bool where a value of false indicates the device is not providing timestamps and a value of true means that it is.
- [`nominalSampleRate`](audiohardwareclock/nominalsamplerate.md) — A Double that indicates the current nominal sample rate of the device.
- [`outputLatency`](audiohardwareclock/outputlatency.md) — An Int containing the number of frames of output latency in the clock.
- [`transportType`](audiohardwareclock/transporttype.md) — A UInt32 whose value indicates how the object is connected to the CPU. Constants for some of the values for this property can be found in the enum in the AudioDevice Constants section of AudioHardwareBase.h.
- [`uid`](audiohardwareclock/uid.md) — A String that contains a persistent identifier for the clock device. A clock’s UID is persistent across boots. The content of the UID string is a black box and may contain information that is unique to a particular instance of an clock’s...

### Instance Methods

- [`setNominalSampleRate(_:)`](audiohardwareclock/setnominalsamplerate(__)~b281c6.md) — Set the nominalSampleRate property.

## Relationships

### Inherits From

- [`AudioHardwareObject`](audiohardwareobject.md) — The audio HAL provides an abstraction through which applications can access audio hardware. To do this, the HAL provides a small set of audio objects that provide access to the various pieces of the system. Audio objects all have a set o...

### Inherited By

- [`AudioHardwareDevice`](audiohardwaredevice.md) — Instances of the AudioHardwareDevice class encapsulate individual audio devices. An audio device serves as the basic unit of IO. AudioHardwareDevice provides properties and methods to access and manipulate a device’s state and run IO.

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
