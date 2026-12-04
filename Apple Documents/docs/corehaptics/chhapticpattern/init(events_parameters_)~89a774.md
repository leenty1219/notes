---
title: "init(events:parameters:)"
path: /documentation/corehaptics/chhapticpattern/init(events:parameters:)
url: https://developer.apple.com/documentation/corehaptics/chhapticpattern/init(events:parameters:)
kind: init
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# init(events:parameters:)

*Initializer*

Constructs a haptic pattern from a series of events and parameters.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
init(events: [CHHapticEvent], parameters: [CHHapticDynamicParameter]) throws
```

## Parameters

- `events`: An array of events that make up the haptic pattern.
- `parameters`: An array of dynamic parameters that define how the haptic pattern’s parameters change over time.

## See Also

### Creating a Haptic Pattern

- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Creates a haptic pattern with the contents of an AHAP file.
- [`init(events:parameterCurves:)`](init(events_parametercurves_)~5e5001.md) — Constructs a haptic pattern from a series of events and parameter curves.
- [`init(dictionary:)`](init(dictionary_)~7b3592.md) — Creates a haptic pattern from a property list dictionary.
- [`CHHapticPattern.Key`](key.md) — Constants that define the keys you use to create a haptic pattern dictionary.
