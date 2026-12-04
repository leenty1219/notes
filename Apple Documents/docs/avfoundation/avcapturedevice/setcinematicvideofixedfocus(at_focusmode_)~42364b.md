---
title: "setCinematicVideoFixedFocus(at:focusMode:)"
path: /documentation/avfoundation/avcapturedevice/setcinematicvideofixedfocus(at:focusmode:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/setcinematicvideofixedfocus(at:focusmode:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# setCinematicVideoFixedFocus(at:focusMode:)

*Instance Method*

Fix focus at a distance.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
func setCinematicVideoFixedFocus(at point: CGPoint, focusMode: AVCaptureDevice.CinematicVideoFocusMode)
```

## Parameters

- `point`: A normalized point of interest (i.e., [0,1]) in the coordinate space of the device.
- `focusMode`: Specify whether to focus strongly or weakly.

## Discussion

The distance at which focus is set is determined internally using signals such as depth data.

## See Also

### Configuring Cinematic video

- [`setCinematicVideoTrackingFocus(at:focusMode:)`](setcinematicvideotrackingfocus(at_focusmode_)~6f061a.md) — Focus on and start tracking an object if it can be detected at the region specified by the point.
- [`setCinematicVideoTrackingFocus(detectedObjectID:focusMode:)`](setcinematicvideotrackingfocus(detectedobjectid_focusmode_)~bab44f.md) — Focus on and start tracking a detected object.
- [`AVCaptureDevice.CinematicVideoFocusMode`](cinematicvideofocusmode.md) — Constants indicating the focus behavior when recording a Cinematic Video.
- [`AVCaptureSceneMonitoringStatus`](../avcapturescenemonitoringstatus.md) — An informative status about the scene observed by the device.
- [`notEnoughLight`](../avcapturescenemonitoringstatus/notenoughlight.md) — The light level of the current scene is insufficient for the current set of features to function optimally.
- [`cinematicVideoCaptureSceneMonitoringStatuses`](cinematicvideocapturescenemonitoringstatuses.md) — The current scene monitoring statuses related to Cinematic Video capture.
