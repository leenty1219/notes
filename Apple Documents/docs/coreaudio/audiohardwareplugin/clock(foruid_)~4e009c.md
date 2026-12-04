---
title: "clock(forUID:)"
path: /documentation/coreaudio/audiohardwareplugin/clock(foruid:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwareplugin/clock(foruid:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# clock(forUID:)

*Instance Method*

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func clock(forUID UID: String) throws -> AudioHardwareClock?
```

## Parameters

- `UID`: The String UID of the clock object to obtain.

## Return Value

The AudioHardwareClock that corresponds with the given UID, or nil if the UID does not correspond with any box object.
