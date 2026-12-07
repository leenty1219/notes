---
title: "convertToDecibels(fromScalar:)"
path: /documentation/coreaudio/audiohardwarecontrol/converttodecibels(fromscalar:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwarecontrol/converttodecibels(fromscalar:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# convertToDecibels(fromScalar:)

*Instance Method*

Convert a volume scalar value to the equivalent dB value.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func convertToDecibels(fromScalar scalar: Float) throws -> Float
```

## Parameters

- `scalar`: A Float representing the volume scalar value to convert.

## Return Value

A Float representing the equivalent dB value.
