---
title: "init(dictionary:)"
path: /documentation/corehaptics/chhapticpattern/init(dictionary:)
url: https://developer.apple.com/documentation/corehaptics/chhapticpattern/init(dictionary:)
kind: init
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# init(dictionary:)

*Initializer*

Creates a haptic pattern from a property list dictionary.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
init(dictionary patternDict: [CHHapticPattern.Key : Any]) throws
```

## Parameters

- `patternDict`: A dictionary that defines the haptic pattern and its parameters.

## See Also

### Creating a Haptic Pattern

- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Creates a haptic pattern with the contents of an AHAP file.
- [`init(events:parameterCurves:)`](init(events_parametercurves_)~5e5001.md) — Constructs a haptic pattern from a series of events and parameter curves.
- [`init(events:parameters:)`](init(events_parameters_)~89a774.md) — Constructs a haptic pattern from a series of events and parameters.
- [`CHHapticPattern.Key`](key.md) — Constants that define the keys you use to create a haptic pattern dictionary.
