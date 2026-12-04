---
title: "setVolumeScalarValue(_:)"
path: /documentation/coreaudio/audiohardwarecontrol/setvolumescalarvalue(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwarecontrol/setvolumescalarvalue(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# setVolumeScalarValue(_:)

*Instance Method*

Set the volumeScalarValue property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func setVolumeScalarValue(_ value: Float) throws
```

## Parameters

- `value`: A Float that represents the value of the volume control. The range is between 0.0 and 1.0 (inclusive).
