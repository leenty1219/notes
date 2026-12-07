---
title: "AVCaptureDevice.CinematicVideoFocusMode"
path: /documentation/avfoundation/avcapturedevice/cinematicvideofocusmode
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/cinematicvideofocusmode
kind: enum
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# AVCaptureDevice.CinematicVideoFocusMode

*Enumeration*

Constants indicating the focus behavior when recording a Cinematic Video.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
enum CinematicVideoFocusMode
```

## Topics

### Focus modes

- [`AVCaptureDevice.CinematicVideoFocusMode.none`](cinematicvideofocusmode/none.md) — Indicates that no focus mode is specified, in which case weak focus is used as default.
- [`AVCaptureDevice.CinematicVideoFocusMode.strong`](cinematicvideofocusmode/strong.md) — Indicates that the subject should remain in focus until it exits the scene.
- [`AVCaptureDevice.CinematicVideoFocusMode.weak`](cinematicvideofocusmode/weak.md) — Indicates that the Cinematic Video algorithm should automatically adjust focus according to the prominence of the subjects in the scene.

### Initializers

- [`init(rawValue:)`](cinematicvideofocusmode/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring Cinematic video

- [`setCinematicVideoFixedFocus(at:focusMode:)`](setcinematicvideofixedfocus(at_focusmode_)~42364b.md) — Fix focus at a distance.
- [`setCinematicVideoTrackingFocus(at:focusMode:)`](setcinematicvideotrackingfocus(at_focusmode_)~6f061a.md) — Focus on and start tracking an object if it can be detected at the region specified by the point.
- [`setCinematicVideoTrackingFocus(detectedObjectID:focusMode:)`](setcinematicvideotrackingfocus(detectedobjectid_focusmode_)~bab44f.md) — Focus on and start tracking a detected object.
- [`AVCaptureSceneMonitoringStatus`](../avcapturescenemonitoringstatus.md) — An informative status about the scene observed by the device.
- [`notEnoughLight`](../avcapturescenemonitoringstatus/notenoughlight.md) — The light level of the current scene is insufficient for the current set of features to function optimally.
- [`cinematicVideoCaptureSceneMonitoringStatuses`](cinematicvideocapturescenemonitoringstatuses.md) — The current scene monitoring statuses related to Cinematic Video capture.
