---
title: "init(parameterID:scope:element:value:)"
path: /documentation/avfaudio/avparameterevent/init(parameterid:scope:element:value:)
url: https://developer.apple.com/documentation/avfaudio/avparameterevent/init(parameterid:scope:element:value:)
kind: init
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# init(parameterID:scope:element:value:)

*Initializer*

Creates an event with a parameter identifier, scope, element, and value for the parameter to set.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
init(parameterID: UInt32, scope: UInt32, element: UInt32, value: Float)
```

## Parameters

- `parameterID`: The identifier of the parameter.
- `scope`: The audio unit scope for the parameter.
- `element`: The element index in the scope.
- `value`: The value of the parameter to set.

## Discussion

For more information about the parameters, see [`AudioUnitParameterID`](../../audiotoolbox/audiounitparameterid.md), [`AudioUnitScope`](../../audiotoolbox/audiounitscope.md), and [`AudioUnitElement`](../../audiotoolbox/audiounitelement.md). The valid range of values depend on the parameter you set.
