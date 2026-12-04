---
title: "AudioHardwareAggregateDevice"
path: /documentation/coreaudio/audiohardwareaggregatedevice
url: https://developer.apple.com/documentation/coreaudio/audiohardwareaggregatedevice
kind: class
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# AudioHardwareAggregateDevice

*Class*

Instances of the AudioHardwareAggregateDevice class encapsulate a single audio aggregate device, which is a virtual device that combines the input and output streams of multiple real devices or taps. It also synchonizes the clocks of its subdevices and subtaps when running IO to ensure streams are aligned.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
class AudioHardwareAggregateDevice
```

## Topics

### Initializers

- [`init(id:)`](audiohardwareaggregatedevice/init(id_)~9f294d.md)

### Instance Properties

- [`activeSubdevices`](audiohardwareaggregatedevice/activesubdevices.md) — An array of AudioHardwareClocks for all the active subdevices in the aggregate device.
- [`activeSubtaps`](audiohardwareaggregatedevice/activesubtaps.md) — An array of AudioHardwareTaps for all the active subtaps in the aggregate device.
- [`clockSource`](audiohardwareaggregatedevice/clocksource.md) — The device, clock, or tap that is currently serving as the time base of the aggregate device.
- [`composition`](audiohardwareaggregatedevice/composition.md) — A Dictionary that describes the composition of the aggregate device. The keys for this CFDicitionary are defined in the AudioAggregateDevice Constants section of AudioHardware.h
- [`subdevices`](audiohardwareaggregatedevice/subdevices.md) — An array of AudioHardwareClocks representing all the devices and clocks, active or inactive, contained in the aggregate device. The order of the items in the array is significant and is used to determine the order of the streams of the a...
- [`subtaps`](audiohardwareaggregatedevice/subtaps.md) — An array of AudioHardwareTaps for all the subtaps contained in the aggregate device.

### Instance Methods

- [`setClockSource(_:)`](audiohardwareaggregatedevice/setclocksource(__)~fe112c.md) — Set the clockSource property.
- [`setComposition(_:)`](audiohardwareaggregatedevice/setcomposition(__)~aa6949.md) — Set the composition property.
- [`setSubdevices(_:)`](audiohardwareaggregatedevice/setsubdevices(__)~9bc219.md) — Set the subdevices property.
- [`setSubtaps(_:)`](audiohardwareaggregatedevice/setsubtaps(__)~e8afb6.md) — Set the subtaps property.

## Relationships

### Inherits From

- [`AudioHardwareDevice`](audiohardwaredevice.md) — Instances of the AudioHardwareDevice class encapsulate individual audio devices. An audio device serves as the basic unit of IO. AudioHardwareDevice provides properties and methods to access and manipulate a device’s state and run IO.

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
