---
title: "convertSystemUnitsToHostTime(_:)"
path: /documentation/coremedia/cmclock/convertsystemunitstohosttime(_:)
url: https://developer.apple.com/documentation/coremedia/cmclock/convertsystemunitstohosttime(_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# convertSystemUnitsToHostTime(_:)

*Type Method*

Converts a host time from native units to a time structure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func convertSystemUnitsToHostTime(_ systemUnits: UInt64) -> CMTime
```

## Parameters

- `systemUnits`: The host time to convert.

## See Also

### Converting Time

- [`convertHostTimeToSystemUnits(_:)`](converthosttimetosystemunits(__)~d778e7.md) — Converts a host time from a time structure to the host time’s native units.
