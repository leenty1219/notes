---
title: "AudioHardwareProcess"
path: /documentation/coreaudio/audiohardwareprocess
url: https://developer.apple.com/documentation/coreaudio/audiohardwareprocess
kind: class
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# AudioHardwareProcess

*Class*

Instances of the AudioHardwareProcess class encapsulate a single audio process, which contains information about a client process connected to the HAL.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
class AudioHardwareProcess
```

## Topics

### Initializers

- [`init(id:)`](audiohardwareprocess/init(id_)~9f294d.md)

### Instance Properties

- [`bundleID`](audiohardwareprocess/bundleid.md) — A String that contains the bundle ID of the process.
- [`devices`](audiohardwareprocess/devices.md) — An array of AudioHardwareDevices that represent the devices currently used by the process for output.
- [`isRunning`](audiohardwareprocess/isrunning.md) — A Bool where a value of true indicates that there is audio IO in progress in the process.
- [`isRunningInput`](audiohardwareprocess/isrunninginput.md) — A Bool where a value of true indicates that the process is running IO and there is at least one active input stream.
- [`isRunningOutput`](audiohardwareprocess/isrunningoutput.md) — A Bool where a value of true indicates that the process is running IO and there is at least one active output stream.
- [`pid`](audiohardwareprocess/pid.md) — A pid_t indicating the process ID associated with the process.

## Relationships

### Inherits From

- [`AudioHardwareObject`](audiohardwareobject.md) — The audio HAL provides an abstraction through which applications can access audio hardware. To do this, the HAL provides a small set of audio objects that provide access to the various pieces of the system. Audio objects all have a set o...

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
