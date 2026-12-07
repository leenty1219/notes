---
title: "init(contentsOf:)"
path: /documentation/corehaptics/chhapticpattern/init(contentsof:)
url: https://developer.apple.com/documentation/corehaptics/chhapticpattern/init(contentsof:)
kind: init
module: Core Haptics
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# init(contentsOf:)

*Initializer*

Creates a haptic pattern with the contents of an AHAP file.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
init(contentsOf ahapURL: URL) throws
```

## Parameters

- `ahapURL`: A URL to an AHAP file that describes a pattern.

## See Also

### Creating a Haptic Pattern

- [`init(events:parameterCurves:)`](init(events_parametercurves_)~5e5001.md) — Constructs a haptic pattern from a series of events and parameter curves.
- [`init(events:parameters:)`](init(events_parameters_)~89a774.md) — Constructs a haptic pattern from a series of events and parameters.
- [`init(dictionary:)`](init(dictionary_)~7b3592.md) — Creates a haptic pattern from a property list dictionary.
- [`CHHapticPattern.Key`](key.md) — Constants that define the keys you use to create a haptic pattern dictionary.
