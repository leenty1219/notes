---
title: "routeChangeNotification"
path: /documentation/avfaudio/avaudiosession/routechangenotification
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/routechangenotification
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# routeChangeNotification

*Type Property*

A notification the system posts when its audio route changes.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class let routeChangeNotification: NSNotification.Name
```

## Mentioned in

- [Responding to audio route changes](../responding-to-audio-route-changes.md)

## Discussion

The [`userInfo`](../../foundation/nsnotification/userinfo.md) dictionary of this notification contains the [`AVAudioSessionRouteChangeReasonKey`](../avaudiosessionroutechangereasonkey.md) and [`AVAudioSessionRouteChangePreviousRouteKey`](../avaudiosessionroutechangepreviousroutekey.md) keys, which provide information about the route change.

See [Responding to audio route changes](../responding-to-audio-route-changes.md) for more information on using this notification.

The system posts this notification on a secondary thread.

## Topics

### User info keys

- [`AVAudioSessionRouteChangeReasonKey`](../avaudiosessionroutechangereasonkey.md) — A user info key that’s used to retrieve the route change reason.
- [`AVAudioSessionRouteChangePreviousRouteKey`](../avaudiosessionroutechangepreviousroutekey.md) — A user info key that’s used to retrieve the previously active audio session route.

### User info values

- [`AVAudioSession.RouteChangeReason`](routechangereason.md) — Constants that indicate the reason for an audio route change.

## See Also

### Inspecting the current route

- [`currentRoute`](currentroute.md) — A description of the current audio route’s input and output ports.
- [`AVAudioSessionRouteDescription`](../avaudiosessionroutedescription.md) — An object that describes the input and output ports associated with a session’s audio route.
- [`AVAudioSessionPortDescription`](../avaudiosessionportdescription.md) — Information about the capabilities of the port and the hardware channels it supports.
