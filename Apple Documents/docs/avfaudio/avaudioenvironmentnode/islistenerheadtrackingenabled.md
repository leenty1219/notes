---
title: "isListenerHeadTrackingEnabled"
path: /documentation/avfaudio/avaudioenvironmentnode/islistenerheadtrackingenabled
url: https://developer.apple.com/documentation/avfaudio/avaudioenvironmentnode/islistenerheadtrackingenabled
kind: property
module: AVFAudio
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# isListenerHeadTrackingEnabled

*Instance Property*

A Boolean value that indicates whether the listener orientation is automatically rotated based on head orientation.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
var isListenerHeadTrackingEnabled: Bool { get set }
```

## Discussion

To enable head tracking, your app must have the [`com.apple.developer.coremotion.head-pose`](../../bundleresources/entitlements/com.apple.developer.coremotion.head-pose.md) entitlement.

Set this value to [`true`](../../swift/true.md) to enable head tracking with compatible AirPods.

## See Also

### Positioning the listener

- [`listenerPosition`](listenerposition.md) — The listener’s position in the 3D environment.
- [`listenerAngularOrientation`](listenerangularorientation.md) — The listener’s angular orientation in the environment.
- [`listenerVectorOrientation`](listenervectororientation.md) — The listener’s vector orientation in the environment.
