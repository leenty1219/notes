---
title: "init(events:parameterCurves:)"
path: /documentation/corehaptics/chhapticpattern/init(events:parametercurves:)
url: https://developer.apple.com/documentation/corehaptics/chhapticpattern/init(events:parametercurves:)
kind: init
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# init(events:parameterCurves:)

*Initializer*

Constructs a haptic pattern from a series of events and parameter curves.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
init(events: [CHHapticEvent], parameterCurves: [CHHapticParameterCurve]) throws
```

## Parameters

- `events`: An array of events that make up the haptic pattern.
- `parameterCurves`: An array of parameter curves that define how the haptic pattern’s parameters change over time.

## See Also

### Creating a Haptic Pattern

- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Creates a haptic pattern with the contents of an AHAP file.
- [`init(events:parameters:)`](init(events_parameters_)~89a774.md) — Constructs a haptic pattern from a series of events and parameters.
- [`init(dictionary:)`](init(dictionary_)~7b3592.md) — Creates a haptic pattern from a property list dictionary.
- [`CHHapticPattern.Key`](key.md) — Constants that define the keys you use to create a haptic pattern dictionary.
