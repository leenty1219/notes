---
title: "listenerVectorOrientation"
path: /documentation/avfaudio/avaudioenvironmentnode/listenervectororientation
url: https://developer.apple.com/documentation/avfaudio/avaudioenvironmentnode/listenervectororientation
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# listenerVectorOrientation

*Instance Property*

The listener’s vector orientation in the environment.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var listenerVectorOrientation: AVAudio3DVectorOrientation { get set }
```

## Discussion

The default orientation is with the listener looking directly along the negative z-axis (forward).

The node expresses a forward vector orientation as `(0, 0, -1)`, and an up vector as `(0, 1, 0)`.

Changing this property results in a corresponding change in the [`listenerAngularOrientation`](listenerangularorientation.md) property.

## See Also

### Positioning the listener

- [`listenerPosition`](listenerposition.md) — The listener’s position in the 3D environment.
- [`listenerAngularOrientation`](listenerangularorientation.md) — The listener’s angular orientation in the environment.
- [`isListenerHeadTrackingEnabled`](islistenerheadtrackingenabled.md) — A Boolean value that indicates whether the listener orientation is automatically rotated based on head orientation.
