---
title: "listenerPosition"
path: /documentation/avfaudio/avaudioenvironmentnode/listenerposition
url: https://developer.apple.com/documentation/avfaudio/avaudioenvironmentnode/listenerposition
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# listenerPosition

*Instance Property*

The listener’s position in the 3D environment.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var listenerPosition: AVAudio3DPoint { get set }
```

## Discussion

The system specifies the coordinates in meters.

## See Also

### Positioning the listener

- [`listenerAngularOrientation`](listenerangularorientation.md) — The listener’s angular orientation in the environment.
- [`listenerVectorOrientation`](listenervectororientation.md) — The listener’s vector orientation in the environment.
- [`isListenerHeadTrackingEnabled`](islistenerheadtrackingenabled.md) — A Boolean value that indicates whether the listener orientation is automatically rotated based on head orientation.
