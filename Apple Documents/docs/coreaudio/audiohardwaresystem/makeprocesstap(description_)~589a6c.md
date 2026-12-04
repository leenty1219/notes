---
title: "makeProcessTap(description:)"
path: /documentation/coreaudio/audiohardwaresystem/makeprocesstap(description:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/makeprocesstap(description:)
kind: method
module: Core Audio
platforms: "macOS 15.0+"
---

# makeProcessTap(description:)

*Instance Method*

Creates a new tap using the provided description.

**Availability:** macOS 15.0+

```swift
func makeProcessTap(description: CATapDescription) throws -> AudioHardwareTap?
```

## Parameters

- `description`: The CATapDescription that specifies how to build the Tap.

## Return Value

An AudioHardwareTap representing the newly created tap.
