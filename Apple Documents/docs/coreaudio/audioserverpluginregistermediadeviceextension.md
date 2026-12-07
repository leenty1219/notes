---
title: "AudioServerPlugInRegisterMediaDeviceExtension"
path: /documentation/coreaudio/audioserverpluginregistermediadeviceextension
url: https://developer.apple.com/documentation/coreaudio/audioserverpluginregistermediadeviceextension
kind: func
module: Core Audio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AudioServerPlugInRegisterMediaDeviceExtension

*Function*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```occ
extern OSStatus AudioServerPlugInRegisterMediaDeviceExtension(AudioServerPlugInDriverRef inPlugIn, void (^interruptionHandler)());
```

## Parameters

- `inPlugIn`: The plug-in interface that will be called by the system.
- `interruptionHandler`: The handler that will be called when the connection to the audio server is interrupted

## Return Value

An OSStatus indicating success or failure.

## Discussion

This is used to register an AudioServerPlugin interface to host a driver for a remote media device to be used in conjunction with [Creating a media device extension](../mediadevice/creating-a-media-device-extension.md).

AudioServerPlugIns that are registered this way are restricted to presenting a single output audio device, which must have a transport type of [`kAudioDeviceTransportTypeRemoteScreen`](kaudiodevicetransporttyperemotescreen.md) or [`kAudioDeviceTransportTypeRemoteStreaming`](kaudiodevicetransporttyperemotestreaming.md). If these conditions are not met, the registration will fail with a result of [`kAudioHardwareIllegalOperationError`](kaudiohardwareillegaloperationerror.md). It is also expected that the device UID ([`kAudioDevicePropertyDeviceUID`](kaudiodevicepropertydeviceuid.md)) matches the [`MediaOutputDevice`](../mediadevice/mediaoutputdevice.md)’s [`id`](../mediadevice/mediaoutputdevice/id.md).
