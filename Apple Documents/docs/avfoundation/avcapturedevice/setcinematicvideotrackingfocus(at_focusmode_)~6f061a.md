---
title: "setCinematicVideoTrackingFocus(at:focusMode:)"
path: /documentation/avfoundation/avcapturedevice/setcinematicvideotrackingfocus(at:focusmode:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/setcinematicvideotrackingfocus(at:focusmode:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# setCinematicVideoTrackingFocus(at:focusMode:)

*Instance Method*

Focus on and start tracking an object if it can be detected at the region specified by the point.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
func setCinematicVideoTrackingFocus(at point: CGPoint, focusMode: AVCaptureDevice.CinematicVideoFocusMode)
```

## Parameters

- `point`: A normalized point of interest (i.e., [0,1]) in the coordinate space of the device.
- `focusMode`: Specify whether to focus strongly or weakly.

## See Also

### Configuring Cinematic video

- [`setCinematicVideoFixedFocus(at:focusMode:)`](setcinematicvideofixedfocus(at_focusmode_)~42364b.md) — Fix focus at a distance.
- [`setCinematicVideoTrackingFocus(detectedObjectID:focusMode:)`](setcinematicvideotrackingfocus(detectedobjectid_focusmode_)~bab44f.md) — Focus on and start tracking a detected object.
- [`AVCaptureDevice.CinematicVideoFocusMode`](cinematicvideofocusmode.md) — Constants indicating the focus behavior when recording a Cinematic Video.
- [`AVCaptureSceneMonitoringStatus`](../avcapturescenemonitoringstatus.md) — An informative status about the scene observed by the device.
- [`notEnoughLight`](../avcapturescenemonitoringstatus/notenoughlight.md) — The light level of the current scene is insufficient for the current set of features to function optimally.
- [`cinematicVideoCaptureSceneMonitoringStatuses`](cinematicvideocapturescenemonitoringstatuses.md) — The current scene monitoring statuses related to Cinematic Video capture.
