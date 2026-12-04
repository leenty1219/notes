---
title: "init(parameterID:value:relativeTime:)"
path: /documentation/corehaptics/chhapticdynamicparameter/init(parameterid:value:relativetime:)
url: https://developer.apple.com/documentation/corehaptics/chhapticdynamicparameter/init(parameterid:value:relativetime:)
kind: init
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# init(parameterID:value:relativeTime:)

*Initializer*

Creates a dynamic parameter from its ID, value, and start time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
init(parameterID: CHHapticDynamicParameter.ID, value: Float, relativeTime time: TimeInterval)
```

## Parameters

- `parameterID`: The ID indicating the type of the dynamic parameter.
- `value`: The value of the dynamic parameter.
- `time`: The time at which to send the dynamic parameter.

## See Also

### Creating a Dynamic Parameter

- [`CHHapticDynamicParameter.ID`](id.md) — The identifier that reveals the type of property associated with a dynamic parameter.
