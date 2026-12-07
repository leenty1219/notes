---
title: "setCinematicVideoTrackingFocus(detectedObjectID:focusMode:)"
path: /documentation/avfoundation/avcapturedevice/setcinematicvideotrackingfocus(detectedobjectid:focusmode:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/setcinematicvideotrackingfocus(detectedobjectid:focusmode:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# setCinematicVideoTrackingFocus(detectedObjectID:focusMode:)

*Instance Method*

Focus on and start tracking a detected object.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
func setCinematicVideoTrackingFocus(detectedObjectID: Int, focusMode: AVCaptureDevice.CinematicVideoFocusMode)
```

## Parameters

- `detectedObjectID`: The ID of the detected object.
- `focusMode`: Specify whether to focus strongly or weakly.

## See Also

### Configuring Cinematic video

- [`setCinematicVideoFixedFocus(at:focusMode:)`](setcinematicvideofixedfocus(at_focusmode_)~42364b.md) — Fix focus at a distance.
- [`setCinematicVideoTrackingFocus(at:focusMode:)`](setcinematicvideotrackingfocus(at_focusmode_)~6f061a.md) — Focus on and start tracking an object if it can be detected at the region specified by the point.
- [`AVCaptureDevice.CinematicVideoFocusMode`](cinematicvideofocusmode.md) — Constants indicating the focus behavior when recording a Cinematic Video.
- [`AVCaptureSceneMonitoringStatus`](../avcapturescenemonitoringstatus.md) — An informative status about the scene observed by the device.
- [`notEnoughLight`](../avcapturescenemonitoringstatus/notenoughlight.md) — The light level of the current scene is insufficient for the current set of features to function optimally.
- [`cinematicVideoCaptureSceneMonitoringStatuses`](cinematicvideocapturescenemonitoringstatuses.md) — The current scene monitoring statuses related to Cinematic Video capture.
