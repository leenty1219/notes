---
title: "AVAudioSession.SetActiveOptions"
path: /documentation/avfaudio/avaudiosession/setactiveoptions
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setactiveoptions
kind: struct
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.SetActiveOptions

*Structure*

Options that provide additional information about your app’s audio intentions upon session deactivation.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
struct SetActiveOptions
```

## Overview

Use this option to request that the system notify an interrupted app that the interruption has ended and it may resume playback. This option is only valid on session deactivation.

## Topics

### Creating an activation option

- [`init(rawValue:)`](setactiveoptions/init(rawvalue_)~856649.md) — Creates a new instance with the raw value you specify.

### Getting standard  options

- [`notifyOthersOnDeactivation`](setactiveoptions/notifyothersondeactivation.md) — An option that indicates that the system should notify other apps that you’ve deactivated your app’s audio session.
- [`AVAudioSessionSetActiveFlags_NotifyOthersOnDeactivation`](../avaudiosessionsetactiveflags_notifyothersondeactivation.md) — A flag that indicates that when your audio session deactivates, any audio sessions that your audio session interrupted can reactivate themselves. *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.
