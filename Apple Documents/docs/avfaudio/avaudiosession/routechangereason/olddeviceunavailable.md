---
title: "AVAudioSession.RouteChangeReason.oldDeviceUnavailable"
path: /documentation/avfaudio/avaudiosession/routechangereason/olddeviceunavailable
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/routechangereason/olddeviceunavailable
kind: case
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.RouteChangeReason.oldDeviceUnavailable

*Case*

A value that indicates that the previous audio output path is no longer available.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
case oldDeviceUnavailable
```

## Mentioned in

- [Responding to audio route changes](../../responding-to-audio-route-changes.md)

## See Also

### Identifying route change reasons

- [`AVAudioSession.RouteChangeReason.unknown`](unknown.md) — A value that indicates the reason for the change is unknown.
- [`AVAudioSession.RouteChangeReason.newDeviceAvailable`](newdeviceavailable.md) — A value that indicates a user action, such as plugging in a headset, has made a preferred audio route available.
- [`AVAudioSession.RouteChangeReason.categoryChange`](categorychange.md) — A value that indicates that the category of the session object changed.
- [`AVAudioSession.RouteChangeReason.override`](override.md) — A value that indicates that the output route was overridden by the app.
- [`AVAudioSession.RouteChangeReason.wakeFromSleep`](wakefromsleep.md) — A value that indicates that the route changed when the device woke up from sleep.
- [`AVAudioSession.RouteChangeReason.noSuitableRouteForCategory`](nosuitablerouteforcategory.md) — A value that indicates that the route changed because no suitable route is now available for the specified category.
- [`AVAudioSession.RouteChangeReason.routeConfigurationChange`](routeconfigurationchange.md) — A value that indicates that the configuration for a set of I/O ports has changed.
