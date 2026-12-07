---
title: "CHHapticPattern.Key"
path: /documentation/corehaptics/chhapticpattern/key
url: https://developer.apple.com/documentation/corehaptics/chhapticpattern/key
kind: struct
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticPattern.Key

*Structure*

Constants that define the keys you use to create a haptic pattern dictionary.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
struct Key
```

## Topics

### Haptic Pattern Keys

- [`event`](key/event.md) — A key that identifies the beginning of a haptic event definition.
- [`eventDuration`](key/eventduration.md) — A key that identifies the duration of an event.
- [`eventParameters`](key/eventparameters.md) — A key that identifies the beginning of an array of fixed parameter definitions.
- [`eventType`](key/eventtype.md) — A key that identifies the type of event.
- [`eventWaveformLoopEnabled`](key/eventwaveformloopenabled.md) — A key for a Boolean value that indicates whether to loop custom audio events.
- [`eventWaveformPath`](key/eventwaveformpath.md) — A key that identifies the path to the local file that contains the audio waveform.
- [`eventWaveformUseVolumeEnvelope`](key/eventwaveformusevolumeenvelope.md) — A key that identifies whether audio file playback fades in and out using an envelope.
- [`parameter`](key/parameter.md) — A key that identifies the beginning of a parameter definition.
- [`parameterCurve`](key/parametercurve.md) — A key that identifies the beginning of a parameter curve definition.
- [`parameterCurveControlPoints`](key/parametercurvecontrolpoints.md) — A key that identifies the control points of a parameter curve.
- [`parameterID`](key/parameterid.md) — A key that identifies the parameter ID.
- [`parameterValue`](key/parametervalue.md) — A key that identifies the value of a parameter.
- [`pattern`](key/pattern.md) — A key that identifies the beginning of a haptic pattern definition.
- [`time`](key/time.md) — A key that identifies the relative time for an event or parameter, in seconds.
- [`version`](key/version.md) — A key that identifies rhe version number of a haptic pattern dictionary.

### Initializers

- [`init(rawValue:)`](key/init(rawvalue_)~856649.md) — Creates a pattern key with a string.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a Haptic Pattern

- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Creates a haptic pattern with the contents of an AHAP file.
- [`init(events:parameterCurves:)`](init(events_parametercurves_)~5e5001.md) — Constructs a haptic pattern from a series of events and parameter curves.
- [`init(events:parameters:)`](init(events_parameters_)~89a774.md) — Constructs a haptic pattern from a series of events and parameters.
- [`init(dictionary:)`](init(dictionary_)~7b3592.md) — Creates a haptic pattern from a property list dictionary.
