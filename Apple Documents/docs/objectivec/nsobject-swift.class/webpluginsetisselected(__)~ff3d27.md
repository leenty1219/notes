---
title: "webPlugInSetIsSelected(_:)"
path: /documentation/objectivec/nsobject-swift.class/webpluginsetisselected(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/webpluginsetisselected(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# webPlugInSetIsSelected(_:)

*Instance Method*

Controls plug-in behavior based on its selection.

**Availability:** macOS

```swift
func webPlugInSetIsSelected(_ isSelected: Bool)
```

## Parameters

- `isSelected`: If [`YES`](../yes.md), the plug-in is currently selected. Otherwise, it is not selected.

## Discussion

This may be used, for example, to change the plug-in’s appearance when it is selected by the user.
