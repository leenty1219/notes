---
title: "notEnoughLight"
path: /documentation/avfoundation/avcapturescenemonitoringstatus/notenoughlight
url: https://developer.apple.com/documentation/avfoundation/avcapturescenemonitoringstatus/notenoughlight
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# notEnoughLight

*Type Property*

The light level of the current scene is insufficient for the current set of features to function optimally.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
static let notEnoughLight: AVCaptureSceneMonitoringStatus
```

## See Also

### Configuring Cinematic video

- [`setCinematicVideoFixedFocus(at:focusMode:)`](../avcapturedevice/setcinematicvideofixedfocus(at_focusmode_)~42364b.md) — Fix focus at a distance.
- [`setCinematicVideoTrackingFocus(at:focusMode:)`](../avcapturedevice/setcinematicvideotrackingfocus(at_focusmode_)~6f061a.md) — Focus on and start tracking an object if it can be detected at the region specified by the point.
- [`setCinematicVideoTrackingFocus(detectedObjectID:focusMode:)`](../avcapturedevice/setcinematicvideotrackingfocus(detectedobjectid_focusmode_)~bab44f.md) — Focus on and start tracking a detected object.
- [`AVCaptureDevice.CinematicVideoFocusMode`](../avcapturedevice/cinematicvideofocusmode.md) — Constants indicating the focus behavior when recording a Cinematic Video.
- [`AVCaptureSceneMonitoringStatus`](../avcapturescenemonitoringstatus.md) — An informative status about the scene observed by the device.
- [`cinematicVideoCaptureSceneMonitoringStatuses`](../avcapturedevice/cinematicvideocapturescenemonitoringstatuses.md) — The current scene monitoring statuses related to Cinematic Video capture.
