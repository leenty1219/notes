---
title: "AVAudioSession.RouteChangeReason"
path: /documentation/avfaudio/avaudiosession/routechangereason
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/routechangereason
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.RouteChangeReason

*Enumeration*

Constants that indicate the reason for an audio route change.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
enum RouteChangeReason
```

## Mentioned in

- [Responding to audio route changes](../responding-to-audio-route-changes.md)

## Overview

These constants appear as possible values for the [`AVAudioSessionRouteChangeReasonKey`](../avaudiosessionroutechangereasonkey.md) key in the `userInfo` dictionary in a [`routeChangeNotification`](routechangenotification.md) notification.

## Topics

### Creating a route change reason

- [`init(rawValue:)`](routechangereason/init(rawvalue_)~856649.md)

### Identifying route change reasons

- [`AVAudioSession.RouteChangeReason.unknown`](routechangereason/unknown.md) — A value that indicates the reason for the change is unknown.
- [`AVAudioSession.RouteChangeReason.newDeviceAvailable`](routechangereason/newdeviceavailable.md) — A value that indicates a user action, such as plugging in a headset, has made a preferred audio route available.
- [`AVAudioSession.RouteChangeReason.oldDeviceUnavailable`](routechangereason/olddeviceunavailable.md) — A value that indicates that the previous audio output path is no longer available.
- [`AVAudioSession.RouteChangeReason.categoryChange`](routechangereason/categorychange.md) — A value that indicates that the category of the session object changed.
- [`AVAudioSession.RouteChangeReason.override`](routechangereason/override.md) — A value that indicates that the output route was overridden by the app.
- [`AVAudioSession.RouteChangeReason.wakeFromSleep`](routechangereason/wakefromsleep.md) — A value that indicates that the route changed when the device woke up from sleep.
- [`AVAudioSession.RouteChangeReason.noSuitableRouteForCategory`](routechangereason/nosuitablerouteforcategory.md) — A value that indicates that the route changed because no suitable route is now available for the specified category.
- [`AVAudioSession.RouteChangeReason.routeConfigurationChange`](routechangereason/routeconfigurationchange.md) — A value that indicates that the configuration for a set of I/O ports has changed.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
