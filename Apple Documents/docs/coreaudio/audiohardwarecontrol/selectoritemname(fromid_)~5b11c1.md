---
title: "selectorItemName(fromID:)"
path: /documentation/coreaudio/audiohardwarecontrol/selectoritemname(fromid:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwarecontrol/selectoritemname(fromid:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# selectorItemName(fromID:)

*Instance Method*

Translates the given item ID into a human readable name.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func selectorItemName(fromID ID: UInt32) throws -> String
```

## Parameters

- `ID`: A UInt32 containing the ID of the item to be translated

## Return Value

A String containg the name of the item.
