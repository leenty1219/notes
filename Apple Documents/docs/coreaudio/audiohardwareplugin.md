---
title: "AudioHardwarePlugin"
path: /documentation/coreaudio/audiohardwareplugin
url: https://developer.apple.com/documentation/coreaudio/audiohardwareplugin
kind: class
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# AudioHardwarePlugin

*Class*

Instances of the AudioHardwarePlugin class encapsulate a single audio HAL plugin, which is a CFBundle loaded by the HAL as a driver to implement device-specific properties and routines.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
class AudioHardwarePlugin
```

## Topics

### Initializers

- [`init(id:)`](audiohardwareplugin/init(id_)~9f294d.md)

### Instance Properties

- [`boxes`](audiohardwareplugin/boxes.md) — An array of AudioHardwareBoxes that represent all the box objects currently provided by the plugin.
- [`bundleID`](audiohardwareplugin/bundleid.md) — A String that contains the bundle identifier for the plugin.
- [`clocks`](audiohardwareplugin/clocks.md) — An array of AudioHardwareClocks that represent all the clock objects currently provided by the plugin.
- [`devices`](audiohardwareplugin/devices.md) — An array of AudioHardwareDevices that represent all the devices currently provided by the plugin.

### Instance Methods

- [`box(forUID:)`](audiohardwareplugin/box(foruid_)~fb79b5.md)
- [`clock(forUID:)`](audiohardwareplugin/clock(foruid_)~4e009c.md)
- [`device(forUID:)`](audiohardwareplugin/device(foruid_)~3c62cf.md)

## Relationships

### Inherits From

- [`AudioHardwareObject`](audiohardwareobject.md) — The audio HAL provides an abstraction through which applications can access audio hardware. To do this, the HAL provides a small set of audio objects that provide access to the various pieces of the system. Audio objects all have a set o...

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
