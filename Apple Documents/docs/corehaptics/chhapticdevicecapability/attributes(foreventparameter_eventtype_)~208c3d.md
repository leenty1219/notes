---
title: "attributes(forEventParameter:eventType:)"
path: /documentation/corehaptics/chhapticdevicecapability/attributes(foreventparameter:eventtype:)
url: https://developer.apple.com/documentation/corehaptics/chhapticdevicecapability/attributes(foreventparameter:eventtype:)
kind: method
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# attributes(forEventParameter:eventType:)

*Instance Method*

Returns the haptic device’s attributes for an event parameter.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
func attributes(forEventParameter inParameter: CHHapticEvent.ParameterID, eventType type: CHHapticEvent.EventType) throws -> any CHHapticParameterAttributes
```

## Parameters

- `inParameter`: The event parameter ID whose attributes you seek.
- `type`: A haptic event type to query.

## Return Value

The haptic device’s attributes for the given event parameter ID.

## See Also

### Determining Supported Parameters

- [`attributes(forDynamicParameter:)`](attributes(fordynamicparameter_)~854579.md) — Requests the haptic device’s attributes for a dynamic parameter.
