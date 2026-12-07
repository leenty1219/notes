---
title: "time"
path: /documentation/corehaptics/chhapticpattern/key/time
url: https://developer.apple.com/documentation/corehaptics/chhapticpattern/key/time
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# time

*Type Property*

A key that identifies the relative time for an event or parameter, in seconds.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
static let time: CHHapticPattern.Key
```

## Discussion

The value associated with the key is a real number in units of seconds.

## See Also

### Haptic Pattern Keys

- [`event`](event.md) — A key that identifies the beginning of a haptic event definition.
- [`eventDuration`](eventduration.md) — A key that identifies the duration of an event.
- [`eventParameters`](eventparameters.md) — A key that identifies the beginning of an array of fixed parameter definitions.
- [`eventType`](eventtype.md) — A key that identifies the type of event.
- [`eventWaveformLoopEnabled`](eventwaveformloopenabled.md) — A key for a Boolean value that indicates whether to loop custom audio events.
- [`eventWaveformPath`](eventwaveformpath.md) — A key that identifies the path to the local file that contains the audio waveform.
- [`eventWaveformUseVolumeEnvelope`](eventwaveformusevolumeenvelope.md) — A key that identifies whether audio file playback fades in and out using an envelope.
- [`parameter`](parameter.md) — A key that identifies the beginning of a parameter definition.
- [`parameterCurve`](parametercurve.md) — A key that identifies the beginning of a parameter curve definition.
- [`parameterCurveControlPoints`](parametercurvecontrolpoints.md) — A key that identifies the control points of a parameter curve.
- [`parameterID`](parameterid.md) — A key that identifies the parameter ID.
- [`parameterValue`](parametervalue.md) — A key that identifies the value of a parameter.
- [`pattern`](pattern.md) — A key that identifies the beginning of a haptic pattern definition.
- [`version`](version.md) — A key that identifies rhe version number of a haptic pattern dictionary.
