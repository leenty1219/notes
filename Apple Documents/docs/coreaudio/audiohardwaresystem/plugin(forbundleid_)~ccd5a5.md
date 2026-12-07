---
title: "plugin(forBundleID:)"
path: /documentation/coreaudio/audiohardwaresystem/plugin(forbundleid:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/plugin(forbundleid:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# plugin(forBundleID:)

*Instance Method*

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func plugin(forBundleID ID: String) throws -> AudioHardwarePlugin?
```

## Parameters

- `ID`: The String bundle ID of the plugin object to obtain.

## Return Value

The AudioHardwarePlugin that corresponds with the given bundle ID, or nil if the ID does not correspond with any plugin object.
