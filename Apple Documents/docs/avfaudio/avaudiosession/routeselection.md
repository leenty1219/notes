---
title: "AVAudioSession.RouteSelection"
path: /documentation/avfaudio/avaudiosession/routeselection
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/routeselection
kind: enum
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# AVAudioSession.RouteSelection

*Enumeration*

Constants used to define the active route selection.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
enum RouteSelection
```

## Topics

### Creating a route selection

- [`init(rawValue:)`](routeselection/init(rawvalue_)~856649.md)

### Identifying the selected route

- [`AVAudioSession.RouteSelection.none`](routeselection/none.md) — No route is selected.
- [`AVAudioSession.RouteSelection.local`](routeselection/local.md) — The local device is selected.
- [`AVAudioSession.RouteSelection.external`](routeselection/external.md) — An external device is selected.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Preparing for long-form video playback

- [`prepareRouteSelectionForPlayback(completionHandler:)`](preparerouteselectionforplayback(completionhandler_)~af4ab9.md) — Prepares the route selection for long-form video playback.
