---
title: "hasProperty(address:)"
path: /documentation/coreaudio/audiohardwareobject/hasproperty(address:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwareobject/hasproperty(address:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# hasProperty(address:)

*Instance Method*

Queries an AudioHardwareObject about whether or not it has the given property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func hasProperty(address: AudioObjectPropertyAddress) -> Bool
```

## Parameters

- `address`: An AudioObjectPropertyAddress indicating which property is being queried.

## Return Value

A Bool indicating whether or not the AudioHardwareObject has the given property.
