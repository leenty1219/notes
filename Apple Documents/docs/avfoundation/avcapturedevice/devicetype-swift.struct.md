---
title: "AVCaptureDevice.DeviceType"
path: /documentation/avfoundation/avcapturedevice/devicetype-swift.struct
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/devicetype-swift.struct
kind: struct
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+, visionOS 2.1+"
---

# AVCaptureDevice.DeviceType

*Structure*

A structure that defines the device types the framework supports.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+, visionOS 2.1+

```swift
struct DeviceType
```

## Discussion

Use the device type constants to retrieve devices using an [`AVCaptureDevice.DiscoverySession`](discoverysession.md) object, or when calling the [`default(_:for:position:)`](default(__for_position_)~a37cce.md) method.

## Topics

### Cameras

- [`builtInWideAngleCamera`](devicetype-swift.struct/builtinwideanglecamera.md) — A built-in wide-angle camera device type.
- [`builtInUltraWideCamera`](devicetype-swift.struct/builtinultrawidecamera.md) — A built-in camera device type with a shorter focal length than a wide-angle camera.
- [`builtInTelephotoCamera`](devicetype-swift.struct/builtintelephotocamera.md) — A built-in camera device type with a longer focal length than a wide-angle camera.
- [`builtInDualCamera`](devicetype-swift.struct/builtindualcamera.md) — A built-in camera device type that consists of a wide-angle and telephoto camera.
- [`builtInDualWideCamera`](devicetype-swift.struct/builtindualwidecamera.md) — A built-in camera device type that consists of two cameras of fixed focal length, one ultrawide angle and one wide angle.
- [`builtInTripleCamera`](devicetype-swift.struct/builtintriplecamera.md) — A built-in camera device type that consists of three cameras of fixed focal length, one ultrawide angle, one wide angle, and one telephoto.
- [`continuityCamera`](devicetype-swift.struct/continuitycamera.md) — A Continuity Camera device type.
- [`builtInDuoCamera`](devicetype-swift.struct/builtinduocamera.md) — A built-in dual camera device type. *(deprecated)*

### Microphones

- [`microphone`](devicetype-swift.struct/microphone.md) — A microphone device type.
- [`builtInMicrophone`](devicetype-swift.struct/builtinmicrophone.md) — A built-in microphone. *(deprecated)*

### External devices

- [`external`](devicetype-swift.struct/external.md) — An external device type.
- [`externalUnknown`](devicetype-swift.struct/externalunknown.md) — An unknown external device type. *(deprecated)*

### Desk View

- [`deskViewCamera`](devicetype-swift.struct/deskviewcamera.md) — A virtual overhead camera that captures a user’s desk.

### Depth sensing

- [`builtInLiDARDepthCamera`](devicetype-swift.struct/builtinlidardepthcamera.md) — A device that consists of two cameras, one LiDAR and one YUV.
- [`builtInTrueDepthCamera`](devicetype-swift.struct/builtintruedepthcamera.md) — A device that consists of two cameras, one Infrared and one YUV.

### Initializers

- [`init(rawValue:)`](devicetype-swift.struct/init(rawvalue_)~856649.md) — Creates a capture device type with a string value.

### Type Properties

- [`builtInInnerUltraWideCamera`](devicetype-swift.struct/builtininnerultrawidecamera.md)
- [`builtInOuterUltraWideCamera`](devicetype-swift.struct/builtinouterultrawidecamera.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Identifying a device

- [`uniqueID`](uniqueid.md) — An identifier that uniquely identifies the device.
- [`modelID`](modelid.md) — A model identifier for the device.
- [`localizedName`](localizedname.md) — A localized device name for display in the user interface.
- [`manufacturer`](manufacturer.md) — A human-readable string for the manufacturer of the device.
- [`deviceType`](devicetype-swift.property.md) — The type of device, such as a built-in microphone or wide-angle camera.
- [`position`](position-swift.property.md) — The physical position of the capture device hardware.
- [`AVCaptureDevice.Position`](position-swift.enum.md) — Constants that indicate the physical position of a capture device.
