---
title: "cinematicVideoCaptureSceneMonitoringStatuses"
path: /documentation/avfoundation/avcapturedevice/cinematicvideocapturescenemonitoringstatuses
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/cinematicvideocapturescenemonitoringstatuses
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# cinematicVideoCaptureSceneMonitoringStatuses

*Instance Property*

The current scene monitoring statuses related to Cinematic Video capture.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var cinematicVideoCaptureSceneMonitoringStatuses: Set<AVCaptureSceneMonitoringStatus> { get }
```

## Discussion

Monitor this property via key-value observation to present a UI informing the user that they should reframe their scene for a better Cinematic Video experience (“scene is too dark”).

## See Also

### Configuring Cinematic video

- [`setCinematicVideoFixedFocus(at:focusMode:)`](setcinematicvideofixedfocus(at_focusmode_)~42364b.md) — Fix focus at a distance.
- [`setCinematicVideoTrackingFocus(at:focusMode:)`](setcinematicvideotrackingfocus(at_focusmode_)~6f061a.md) — Focus on and start tracking an object if it can be detected at the region specified by the point.
- [`setCinematicVideoTrackingFocus(detectedObjectID:focusMode:)`](setcinematicvideotrackingfocus(detectedobjectid_focusmode_)~bab44f.md) — Focus on and start tracking a detected object.
- [`AVCaptureDevice.CinematicVideoFocusMode`](cinematicvideofocusmode.md) — Constants indicating the focus behavior when recording a Cinematic Video.
- [`AVCaptureSceneMonitoringStatus`](../avcapturescenemonitoringstatus.md) — An informative status about the scene observed by the device.
- [`notEnoughLight`](../avcapturescenemonitoringstatus/notenoughlight.md) — The light level of the current scene is insufficient for the current set of features to function optimally.
