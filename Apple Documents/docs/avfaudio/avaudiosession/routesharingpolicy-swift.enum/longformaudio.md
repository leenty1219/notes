---
title: "AVAudioSession.RouteSharingPolicy.longFormAudio"
path: /documentation/avfaudio/avaudiosession/routesharingpolicy-swift.enum/longformaudio
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/routesharingpolicy-swift.enum/longformaudio
kind: case
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.RouteSharingPolicy.longFormAudio

*Case*

A policy that routes output to the shared long-form audio output.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
case longFormAudio
```

## Discussion

Apps that play long-form audio, such as music or audio books, can use this policy to play to the same output as the built-in Music and Podcast apps. Long-form audio apps should also use the [`Media Player`](../../../mediaplayer.md) framework to add support for remote control events and to provide Now Playing information.

Apps running in watchOS that use this policy are able to play audio in the background, as long as the audio session can activate an eligible audio route. These apps must activate their audio session using the [`activate(options:completionHandler:)`](../activate(options_completionhandler_)~d95af2.md) method. This ensures that the user has the opportunity to pick an appropriate audio route when the audio session can’t select one automatically.

## See Also

### Choosing a route-sharing policy

- [`AVAudioSession.RouteSharingPolicy.default`](default.md) — A policy that follows standard rules for routing audio output.
- [`AVAudioSession.RouteSharingPolicy.longFormVideo`](longformvideo.md) — A policy that routes output to the shared long-form video output.
- [`AVAudioSession.RouteSharingPolicy.independent`](independent.md) — A policy in which the route picker UI directs videos to a wireless route.
- [`longForm`](longform.md) — A policy that routes output to the shared long-form audio output. *(deprecated)*
