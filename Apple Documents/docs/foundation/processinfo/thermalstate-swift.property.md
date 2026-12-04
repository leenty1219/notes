---
title: "thermalState"
path: /documentation/foundation/processinfo/thermalstate-swift.property
url: https://developer.apple.com/documentation/foundation/processinfo/thermalstate-swift.property
kind: property
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.10.3+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# thermalState

*Instance Property*

The current thermal state of the system.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.10.3+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var thermalState: ProcessInfo.ThermalState { get }
```

## Discussion

At higher thermal states your app should reduce usage of system resources. For more information, see [`ProcessInfo.ThermalState`](thermalstate-swift.enum.md).

## See Also

### Getting the thermal state

- [`ProcessInfo.ThermalState`](thermalstate-swift.enum.md) — Values used to indicate the system’s thermal state.
