---
title: "AVAudioSessionRouteChangeReasonKey"
path: /documentation/avfaudio/avaudiosessionroutechangereasonkey
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionroutechangereasonkey
kind: var
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioSessionRouteChangeReasonKey

*Global Variable*

A user info key that’s used to retrieve the route change reason.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let AVAudioSessionRouteChangeReasonKey: String
```

## Discussion

The associated value is an unsigned integer, provided as an [`NSNumber`](../foundation/nsnumber.md) object, that identifies the reason why the route changed. For a list of possible values, see [`AVAudioSession.RouteChangeReason`](avaudiosession/routechangereason.md).

## See Also

### User info keys

- [`AVAudioSessionRouteChangePreviousRouteKey`](avaudiosessionroutechangepreviousroutekey.md) — A user info key that’s used to retrieve the previously active audio session route.
