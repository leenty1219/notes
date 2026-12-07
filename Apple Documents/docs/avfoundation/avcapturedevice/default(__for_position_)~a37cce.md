---
title: "default(_:for:position:)"
path: /documentation/avfoundation/avcapturedevice/default(_:for:position:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/default(_:for:position:)
kind: method
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+, visionOS 2.1+"
---

# default(_:for:position:)

*Type Method*

Returns the default device for the specified device type, media type, and position.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+, visionOS 2.1+

```swift
class func `default`(_ deviceType: AVCaptureDevice.DeviceType, for mediaType: AVMediaType?, position: AVCaptureDevice.Position) -> AVCaptureDevice?
```

## Parameters

- `deviceType`: The type of capture device to request, such as [`builtInWideAngleCamera`](devicetype-swift.struct/builtinwideanglecamera.md).
- `mediaType`: The type of media to request capture of, such as [`video`](../avmediatype/video.md) or [`audio`](../avmediatype/audio.md).
- `position`: The position of capture device to request relative to system hardware (front- or back-facing). Pass [`AVCaptureDevice.Position.unspecified`](position-swift.enum/unspecified.md) to search for devices regardless of position.

## Return Value

The default system device, or `nil` if no device currently exists that satisfies the specified criteria.

## Mentioned in

- [Choosing a capture device](../choosing-a-capture-device.md)

## Discussion

Use this method to select the system default capture device for a given scenario. For example, to obtain the dual camera on supported hardware and fall back to the standard wide-angle camera otherwise, call this method twice, as shown below.

```swift
// The app's default camera.
var defaultCamera: AVCaptureDevice? {
    // Find the built-in dual camera, if it exists.
    if let device = AVCaptureDevice.default(.builtInDualCamera,
                                            for: .video,
                                            position: .back) {
        return device
    }
    
    // Find the built-in wide-angle camera, if it exists.
    if let device = AVCaptureDevice.default(.builtInWideAngleCamera,
                                            for: .video,
                                            position: .back) {
        return device
    }
    return nil
}
```

## See Also

### Finding and monitoring devices

- [`AVCaptureDevice.DiscoverySession`](discoverysession.md) — An object that finds capture devices that match specific search criteria.
- [`default(for:)`](default(for_)~2213f8.md) — Returns the default device that captures the specified media type.
- [`init(uniqueID:)`](init(uniqueid_)~1bb9f7.md) — Creates an object that represents a device with the specified identifier.
- [`wasConnectedNotification`](wasconnectednotification.md) — A notification the system posts when a new capture device becomes available.
- [`wasDisconnectedNotification`](wasdisconnectednotification.md) — A notification the system posts when an existing device becomes unavailable.
- [`devices(for:)`](devices(for_)~4634bd.md) — Returns devices capable of capturing media of the specified type. *(deprecated)*
- [`devices()`](devices().md) — Returns all available capture devices on the system. *(deprecated)*
