---
title: "value"
path: /documentation/avfoundation/avcaptureslider/value
url: https://developer.apple.com/documentation/avfoundation/avcaptureslider/value
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# value

*Instance Property*

The current value of the slider.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
var value: Float { get set }
```

## Discussion

The default value is the slider’s minimum value. You may set a value only if it’s within the slider’s minimum and maximum values, otherwise the system throws an exception.

> **Important**
>
>  Only modify a slider’s value from the same dispatch queue that you specified in the control’s [`setActionQueue:action:`](setactionqueue_action_~ec14dc.md) method.

## See Also

### Accessing the control value

- [`prominentValues`](prominentvalues-199dz.md) — Values in this array may receive unique visual representations or behaviors.
- [`localizedValueFormat`](localizedvalueformat.md) — A localized string that defines the presentation of the slider’s value.
