---
title: "AVCaptureDeviceInput"
path: /documentation/avfoundation/avcapturedeviceinput
url: https://developer.apple.com/documentation/avfoundation/avcapturedeviceinput
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# AVCaptureDeviceInput

*Class*

An object that provides media input from a capture device to a capture session.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
class AVCaptureDeviceInput
```

## Mentioned in

- [Setting up a capture session](setting-up-a-capture-session.md)

## Overview

This class is a concrete subclass of [`AVCaptureInput`](avcaptureinput.md) that you use to connect a capture device to a capture session.

## Topics

### Creating an input

- [`init(device:)`](avcapturedeviceinput/init(device_)~3cfc92.md) — Creates an input for the specified capture device.

### Configuring video properties

- [`unifiedAutoExposureDefaultsEnabled`](avcapturedeviceinput/unifiedautoexposuredefaultsenabled.md) — A Boolean value that indicates whether the input enables unified auto-exposure defaults.
- [`videoMinFrameDurationOverride`](avcapturedeviceinput/videominframedurationoverride.md) — A time value that acts as a modifier to a capture device’s active video minimum frame duration.

### Configuring audio properties

- [`isMultichannelAudioModeSupported(_:)`](avcapturedeviceinput/ismultichannelaudiomodesupported(__)~b0fe8f.md) — A Boolean value that indicates whether the input supports the specified multichannel audio mode.
- [`multichannelAudioMode`](avcapturedeviceinput/multichannelaudiomode.md) — The multichannel audio mode to apply when recording audio.
- [`AVCaptureMultichannelAudioMode`](avcapturemultichannelaudiomode.md) — Constants that indicate the modes of multichannel audio.
- [`isWindNoiseRemovalSupported`](avcapturedeviceinput/iswindnoiseremovalsupported.md)
- [`isWindNoiseRemovalEnabled`](avcapturedeviceinput/iswindnoiseremovalenabled.md)

### Configuring Cinematic video capture

- [`isCinematicVideoCaptureSupported`](avcapturedeviceinput/iscinematicvideocapturesupported.md) — A BOOL value specifying whether Cinematic Video capture is supported.
- [`isCinematicVideoCaptureEnabled`](avcapturedeviceinput/iscinematicvideocaptureenabled.md) — A BOOL value specifying whether the Cinematic Video effect is being applied to any movie file output, video data output, metadata output, or video preview layer added to the capture session.
- [`simulatedAperture`](avcapturedeviceinput/simulatedaperture.md) — Shallow depth of field simulated aperture.

### Locking frame duration

- [`activeLockedVideoFrameDuration`](avcapturedeviceinput/activelockedvideoframeduration.md) — The receiver’s locked frame duration (the reciprocal of its frame rate). Setting this property guarantees the intra-frame duration delivered by the device input is precisely the frame duration you request.
- [`isLockedVideoFrameDurationSupported`](avcapturedeviceinput/islockedvideoframedurationsupported.md) — Indicates whether the device input supports locked frame durations.

### Synchronizing with external devices

- [`isExternalSyncSupported`](avcapturedeviceinput/isexternalsyncsupported.md) — Indicates whether the device input supports being configured to follow an external sync device.
- [`follow(_:videoFrameDuration:delegate:)`](avcapturedeviceinput/follow(__videoframeduration_delegate_)~71d0cd.md) — Configures the the device input to follow an external sync device at the given frame duration.
- [`unfollowExternalSyncDevice()`](avcapturedeviceinput/unfollowexternalsyncdevice().md) — Discontinues external sync.
- [`activeExternalSyncVideoFrameDuration`](avcapturedeviceinput/activeexternalsyncvideoframeduration.md) — The receiver’s external sync frame duration (the reciprocal of its frame rate) when being driven by an external sync device.
- [`externalSyncDevice`](avcapturedeviceinput/externalsyncdevice.md) — The external sync device currently being followed by this input.

### Accessing the device

- [`device`](avcapturedeviceinput/device.md) — A capture device associated with this input.
- [`ports(for:sourceDeviceType:sourceDevicePosition:)`](avcapturedeviceinput/ports(for_sourcedevicetype_sourcedeviceposition_)~ea5d45.md) — Retrieves a virtual device’s constituent device ports for use in a multi-camera session.

### Instance Properties

- [`isAudioZoomEnabled`](avcapturedeviceinput/isaudiozoomenabled.md) — Whether or not audio zoom is enabled.
- [`isAudioZoomSupported`](avcapturedeviceinput/isaudiozoomsupported.md) — Whether or not audio zoom is supported.

## Relationships

### Inherits From

- [`AVCaptureInput`](avcaptureinput.md) — An abstract superclass for objects that provide input data to a capture session.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Capture devices

- [Choosing a capture device](choosing-a-capture-device.md) — Select the front or back camera, or use advanced features like the TrueDepth camera or dual camera.
- [Adopting smart framing in your camera app](adopting-smart-framing-in-your-camera-app.md) — Capture the optimal shot by providing automatic framing recommendations.
- [Supporting device rotation in your camera app](supporting-device-rotation-in-your-camera-app.md) — Keep your camera preview and captured photos and video upright by applying the angles a rotation coordinator reports.
- [`AVCaptureDevice`](avcapturedevice.md) — An object that represents a hardware or virtual capture device like a camera or microphone.
- [`AVContinuityDevice`](avcontinuitydevice.md) — A class that represents a physical iOS device that’s nearby and can provide access to its cameras and microphones.
- [`AVExternalStorageDevice`](avexternalstoragedevice.md) — Represents a physical external storage device that stores media assets.
- [`AVExternalStorageDeviceDiscoverySession`](avexternalstoragedevicediscoverysession.md) — Informs your app when the external storage devices connect to and disconnect from the system.
