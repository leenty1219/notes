---
title: "convertToScalar(fromDecibels:)"
path: /documentation/coreaudio/audiohardwarecontrol/converttoscalar(fromdecibels:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwarecontrol/converttoscalar(fromdecibels:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# convertToScalar(fromDecibels:)

*Instance Method*

Convert a volume dB value to the equivalent scalar value.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func convertToScalar(fromDecibels decibels: Float) throws -> Float
```

## Parameters

- `decibels`: A Float representing the volume dB value to convert.

## Return Value

A Float representing the equivalent scalar value.
