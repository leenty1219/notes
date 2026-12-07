---
title: "setIsIdentifying(_:)"
path: /documentation/coreaudio/audiohardwareobject/setisidentifying(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwareobject/setisidentifying(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# setIsIdentifying(_:)

*Instance Method*

Set the isIdentifying property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func setIsIdentifying(_ isIdentifying: Bool) throws
```

## Parameters

- `isIdentifying`: A Bool where a value of true indicates that the object’s hardware is drawing attention to itself. A value of false indicates that this function is turned off.
