---
title: "AVAudioSession.RouteSharingPolicy"
path: /documentation/avfaudio/avaudiosession/routesharingpolicy-swift.enum
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/routesharingpolicy-swift.enum
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.RouteSharingPolicy

*Enumeration*

Cases that indicate the possible route-sharing policies for an audio session.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
enum RouteSharingPolicy
```

## Overview

A route-sharing policy allows you to specify that an audio session should route its output to somewhere other than the default system output when alternative routes are available.

## Topics

### Creating a route-sharing policy

- [`init(rawValue:)`](routesharingpolicy-swift.enum/init(rawvalue_)~856649.md)

### Choosing a route-sharing policy

- [`AVAudioSession.RouteSharingPolicy.default`](routesharingpolicy-swift.enum/default.md) — A policy that follows standard rules for routing audio output.
- [`AVAudioSession.RouteSharingPolicy.longFormAudio`](routesharingpolicy-swift.enum/longformaudio.md) — A policy that routes output to the shared long-form audio output.
- [`AVAudioSession.RouteSharingPolicy.longFormVideo`](routesharingpolicy-swift.enum/longformvideo.md) — A policy that routes output to the shared long-form video output.
- [`AVAudioSession.RouteSharingPolicy.independent`](routesharingpolicy-swift.enum/independent.md) — A policy in which the route picker UI directs videos to a wireless route.
- [`longForm`](routesharingpolicy-swift.enum/longform.md) — A policy that routes output to the shared long-form audio output. *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting the route sharing policy

- [`routeSharingPolicy`](routesharingpolicy-swift.property.md) — The active route-sharing policy.
