---
title: "init(parameterID:value:)"
path: /documentation/corehaptics/chhapticeventparameter/init(parameterid:value:)
url: https://developer.apple.com/documentation/corehaptics/chhapticeventparameter/init(parameterid:value:)
kind: init
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# init(parameterID:value:)

*Initializer*

Creates a haptic event parameter from its ID and value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
init(parameterID: CHHapticEvent.ParameterID, value: Float)
```

## Parameters

- `parameterID`: The ID indicating the type of the event parameter.
- `value`: The value of the event parameter.

## See Also

### Creating an Event Parameter

- [`CHHapticEvent.ParameterID`](../chhapticevent/parameterid.md) — An identifier for an event parameter.
