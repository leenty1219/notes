---
title: "device(forUID:)"
path: /documentation/coreaudio/audiohardwareplugin/device(foruid:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwareplugin/device(foruid:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# device(forUID:)

*Instance Method*

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func device(forUID UID: String) throws -> AudioHardwareDevice?
```

## Parameters

- `UID`: A String representing the UID of the device object.

## Return Value

The AudioHardwareDevice that corresponds with the given UID, or nil if the UID does not correspond with any device object.
