---
title: "AVAudioSessionRouteChangePreviousRouteKey"
path: /documentation/avfaudio/avaudiosessionroutechangepreviousroutekey
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionroutechangepreviousroutekey
kind: var
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioSessionRouteChangePreviousRouteKey

*Global Variable*

A user info key that’s used to retrieve the previously active audio session route.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let AVAudioSessionRouteChangePreviousRouteKey: String
```

## Discussion

The value for this key is an [`AVAudioSessionRouteDescription`](avaudiosessionroutedescription.md) object that describes the audio route settings prior to the route change.

## See Also

### User info keys

- [`AVAudioSessionRouteChangeReasonKey`](avaudiosessionroutechangereasonkey.md) — A user info key that’s used to retrieve the route change reason.
