---
title: "volumeScalarValue"
path: /documentation/coreaudio/audiohardwarecontrol/volumescalarvalue
url: https://developer.apple.com/documentation/coreaudio/audiohardwarecontrol/volumescalarvalue
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# volumeScalarValue

*Instance Property*

A Float that represents the value of the volume control. The range is between 0.0 and 1.0 (inclusive).

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var volumeScalarValue: Float { get throws }
```

## Discussion

Note that the set of all Float values between 0.0 and 1.0 inclusive is much larger than the set of actual values that the hardware can select. This means that the Float range has a many to one mapping with the underlying hardware values. As such, setting a scalar value will result in the control taking on the value nearest to what was set.
