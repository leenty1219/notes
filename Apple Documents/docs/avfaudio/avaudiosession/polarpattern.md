---
title: "AVAudioSession.PolarPattern"
path: /documentation/avfaudio/avaudiosession/polarpattern
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/polarpattern
kind: struct
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.PolarPattern

*Structure*

Constants that describe the possible polar patterns of the data source on an iOS device.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
struct PolarPattern
```

## Overview

The direction of a polar pattern is relative to the orientation of the data source. For example, you can use the cardioid pattern with a back-facing data source to more clearly record sound from behind the device, or with a front-facing data source to more clearly record sound from in front of the device (such as the user’s voice).

## Topics

### Creating a polar pattern

- [`init(rawValue:)`](polarpattern/init(rawvalue_)~856649.md) — Creates a new instance with the raw value you specify.

### Getting standard polar patterns

- [`stereo`](polarpattern/stereo.md) — A polar pattern that captures a stereo image of an audio source.
- [`cardioid`](polarpattern/cardioid.md) — A data source that’s most sensitive to sound from the direction of the data source and is nearly insensitive to sound from the opposite direction.
- [`subcardioid`](polarpattern/subcardioid.md) — A data source that’s most sensitive to sound from the direction of the data source and is less sensitive to sound from the opposite direction.
- [`omnidirectional`](polarpattern/omnidirectional.md) — A data source that’s equally sensitive to sound from any direction.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring microphone directivity

- [`selectedPolarPattern`](../avaudiosessiondatasourcedescription/selectedpolarpattern.md) — The data source’s active polar pattern.
- [`supportedPolarPatterns`](../avaudiosessiondatasourcedescription/supportedpolarpatterns.md) — The set of directivity configurations supported by the data source.
- [`preferredPolarPattern`](../avaudiosessiondatasourcedescription/preferredpolarpattern.md) — The preferred directivity configuration for the data source.
- [`setPreferredPolarPattern(_:)`](../avaudiosessiondatasourcedescription/setpreferredpolarpattern(__)~bec492.md) — Selects the preferred directivity configuration for the data source.
