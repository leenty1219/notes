---
title: "tap(forUID:)"
path: /documentation/coreaudio/audiohardwaresystem/tap(foruid:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/tap(foruid:)
kind: method
module: Core Audio
platforms: "macOS 15.0+"
---

# tap(forUID:)

*Instance Method*

**Availability:** macOS 15.0+

```swift
func tap(forUID UID: String) throws -> AudioHardwareTap?
```

## Parameters

- `UID`: The String UID of the tap object to obtain.

## Return Value

The AudioHardwareTap that corresponds with the given UID, or nil if the UID does not correspond with any tap object.
