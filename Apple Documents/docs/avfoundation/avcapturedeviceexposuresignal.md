---
title: "AVCaptureDeviceExposureSignal"
path: /documentation/avfoundation/avcapturedeviceexposuresignal
url: https://developer.apple.com/documentation/avfoundation/avcapturedeviceexposuresignal
kind: struct
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+"
---

# AVCaptureDeviceExposureSignal

*Structure*

Values that can be used to configure the auto exposure system via [`enabledExposureSignals`](avcapturedevice/enabledexposuresignals.md) and associated methods.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+

```swift
struct AVCaptureDeviceExposureSignal
```

## Topics

### Creating an exposure signal

- [`init(rawValue:)`](avcapturedeviceexposuresignal/init(rawvalue_)~856649.md)

### Exposure signals

- [`document`](avcapturedeviceexposuresignal/document.md) — When enabled, auto exposure may close the aperture to improve sharpness of textual scenes.
- [`flicker`](avcapturedeviceexposuresignal/flicker.md) — When enabled, auto exposure may adjust the aperture to help exposure duration avoid synchronization with artificial lighting frequencies.
- [`groupPhoto`](avcapturedeviceexposuresignal/groupphoto.md) — When enabled, auto exposure may close the aperture to increase depth of field when multiple faces are in the scene.
- [`starburst`](avcapturedeviceexposuresignal/starburst.md) — When enabled, auto exposure may open the aperture to remove diffraction artifacts from point light sources.
- [`subjectMotion`](avcapturedeviceexposuresignal/subjectmotion.md) — When enabled, auto exposure may close the aperture or decrease the exposure duration to reduce motion blur when there is a lot of motion in the scene.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring exposure signals

- [`activeExposureSignals`](avcapturedevice/activeexposuresignals.md) — Reports which characteristics the auto exposure system associates with the current scene. Auto exposure may adjust properties such as lens aperture size based on these factors. This property is key-value observable.
- [`enabledExposureSignals`](avcapturedevice/enabledexposuresignals.md) — Can be assigned to control which characteristics AE should use in its decision making, must be a subset of supportedExposureSignals.
- [`supportedExposureSignals`](avcapturedevice/supportedexposuresignals.md) — Indicates what values can be included in `enabledExposureSignals`. This property is key-value observable.
- [`automaticallyEnablesExposureSignals`](avcapturedevice/automaticallyenablesexposuresignals.md) — When true (the default), capture sessions may automatically modify `enabledExposureSignals` based on changes to other device or session properties.
