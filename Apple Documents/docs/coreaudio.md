---
title: "Core Audio"
path: /documentation/coreaudio
url: https://developer.apple.com/documentation/coreaudio
kind: module
module: Core Audio
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# Core Audio

*Framework*

Use the Core Audio framework to interact with device’s audio hardware.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

## Topics

### Drivers

- [Creating an Audio Server Driver Plug-in](coreaudio/creating-an-audio-server-driver-plug-in.md) — Build a virtual audio device by creating a custom driver plug-in.
- [Building an Audio Server Plug-in and Driver Extension](coreaudio/building-an-audio-server-plug-in-and-driver-extension.md) — Create a plug-in and driver extension to support an audio device in macOS.
- [Capturing system audio with Core Audio taps](coreaudio/capturing-system-audio-with-core-audio-taps.md) — Use a Core Audio tap to capture outgoing audio from a process or group of processes.

### Reference

- [Core Audio Structures](coreaudio/core-audio-structures.md)
- [Core Audio Data Types](coreaudio/core-audio-data-types.md)
- [Core Audio Functions](coreaudio/core-audio-functions.md)
- [Core Audio Constants](coreaudio/core-audio-constants.md)
- [Core Audio Enumerations](coreaudio/core-audio-enumerations.md)

### Classes

- [`AudioHardwareAggregateDevice`](coreaudio/audiohardwareaggregatedevice.md) — Instances of the AudioHardwareAggregateDevice class encapsulate a single audio aggregate device, which is a virtual device that combines the input and output streams of multiple real devices or taps. It also synchonizes the clocks of its...
- [`AudioHardwareBox`](coreaudio/audiohardwarebox.md) — Instances of the AudioHardwareBox class encapsulate a single audio box, which is a container for other objects (typically device objects). A box publishes identifying information about itself and can be enabled or disabled. A box’s conte...
- [`AudioHardwareClock`](coreaudio/audiohardwareclock.md) — Instances of the AudioHardwareClock class encapsulate individual audio clocks. All audio devices inherit from the audio clock class, which provides several base properties and contains a list of control objects. Clock objects can be used...
- [`AudioHardwareControl`](coreaudio/audiohardwarecontrol.md) — Instances of the AudioHardwareControl class encapsulate a single audio control, which provides properties that describe/manipulate a particular aspect of the owning device such as gain, mute, data source selection, etc.
- [`AudioHardwareDevice`](coreaudio/audiohardwaredevice.md) — Instances of the AudioHardwareDevice class encapsulate individual audio devices. An audio device serves as the basic unit of IO. AudioHardwareDevice provides properties and methods to access and manipulate a device’s state and run IO.
- [`AudioHardwareObject`](coreaudio/audiohardwareobject.md) — The audio HAL provides an abstraction through which applications can access audio hardware. To do this, the HAL provides a small set of audio objects that provide access to the various pieces of the system. Audio objects all have a set o...
- [`AudioHardwarePlugin`](coreaudio/audiohardwareplugin.md) — Instances of the AudioHardwarePlugin class encapsulate a single audio HAL plugin, which is a CFBundle loaded by the HAL as a driver to implement device-specific properties and routines.
- [`AudioHardwareProcess`](coreaudio/audiohardwareprocess.md) — Instances of the AudioHardwareProcess class encapsulate a single audio process, which contains information about a client process connected to the HAL.
- [`AudioHardwareStream`](coreaudio/audiohardwarestream.md) — Instances of the AudioHardwareStream class encapsulate a single audio stream, which represents a single buffer of data for transferring across the user/kernel boundary. As such, AudioStreams are the gatekeepers of format information. Eac...
- [`AudioHardwareSystem`](coreaudio/audiohardwaresystem.md) — The audio objects in the HAL are arranged in a containment hierarchy. The root of the hierarchy is the one and only instance of the system class. The properties of the AudioHardwareSystem describe the process global settings such as the ...
- [`AudioHardwareTap`](coreaudio/audiohardwaretap.md) — Instances of the AudioHardwareTap class encapsulate a single audio tap, which can capture outgoing audio from a process or group of processes, and be used as an input stream source in an aggregate device.
- [`CATapDescription`](coreaudio/catapdescription.md) — This class describes a tap object that contains an input stream.

### Protocols

- [`PropertyListenerDelegate`](coreaudio/propertylistenerdelegate.md) — A delegate protocol for receiving notifications when properties registered with AudioHardwareObject.addPropertyListener change.

### Structures

- [`AudioHardwareError`](coreaudio/audiohardwareerror.md) — Represents errors returned by the HAL
- [`ManagedAudioChannelLayout`](coreaudio/managedaudiochannellayout.md) — This structure is used to specify channel layouts in files and hardware.

### Variables

- [`kAudioDevicePropertySuggestedReferenceDevice`](coreaudio/kaudiodevicepropertysuggestedreferencedevice.md)
- [`kAudioDevicePropertyWantsControlsRestored`](coreaudio/kaudiodevicepropertywantscontrolsrestored.md)
- [`kAudioDevicePropertyWantsStreamFormatsRestored`](coreaudio/kaudiodevicepropertywantsstreamformatsrestored.md)
- [`kAudioDeviceTransportTypeRemoteScreen`](coreaudio/kaudiodevicetransporttyperemotescreen.md)
- [`kAudioDeviceTransportTypeRemoteStreaming`](coreaudio/kaudiodevicetransporttyperemotestreaming.md)
