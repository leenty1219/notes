---
title: "AVCaptureSceneMonitoringStatus"
path: /documentation/avfoundation/avcapturescenemonitoringstatus
url: https://developer.apple.com/documentation/avfoundation/avcapturescenemonitoringstatus
kind: struct
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# AVCaptureSceneMonitoringStatus

*Structure*

An informative status about the scene observed by the device.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
struct AVCaptureSceneMonitoringStatus
```

## Overview

Some features have certain requirements on the scene (lighting condition for Cinematic Video, for example) to produce optimal results; these [`AVCaptureSceneMonitoringStatus`](avcapturescenemonitoringstatus.md) string constants are used to represent such scene statuses for a given feature.

## Topics

### Status values

- [`notEnoughLight`](avcapturescenemonitoringstatus/notenoughlight.md) — The light level of the current scene is insufficient for the current set of features to function optimally.

### Initializers

- [`init(rawValue:)`](avcapturescenemonitoringstatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring Cinematic video

- [`setCinematicVideoFixedFocus(at:focusMode:)`](avcapturedevice/setcinematicvideofixedfocus(at_focusmode_)~42364b.md) — Fix focus at a distance.
- [`setCinematicVideoTrackingFocus(at:focusMode:)`](avcapturedevice/setcinematicvideotrackingfocus(at_focusmode_)~6f061a.md) — Focus on and start tracking an object if it can be detected at the region specified by the point.
- [`setCinematicVideoTrackingFocus(detectedObjectID:focusMode:)`](avcapturedevice/setcinematicvideotrackingfocus(detectedobjectid_focusmode_)~bab44f.md) — Focus on and start tracking a detected object.
- [`AVCaptureDevice.CinematicVideoFocusMode`](avcapturedevice/cinematicvideofocusmode.md) — Constants indicating the focus behavior when recording a Cinematic Video.
- [`notEnoughLight`](avcapturescenemonitoringstatus/notenoughlight.md) — The light level of the current scene is insufficient for the current set of features to function optimally.
- [`cinematicVideoCaptureSceneMonitoringStatuses`](avcapturedevice/cinematicvideocapturescenemonitoringstatuses.md) — The current scene monitoring statuses related to Cinematic Video capture.
