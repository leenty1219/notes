---
title: "imageBrowser(_:cellWasRightClickedAt:with:)"
path: /documentation/objectivec/nsobject-swift.class/imagebrowser(_:cellwasrightclickedat:with:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/imagebrowser(_:cellwasrightclickedat:with:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# imageBrowser(_:cellWasRightClickedAt:with:)

*Instance Method*

Performs custom tasks when the user right-clicks an item in the image browser view.

**Availability:** macOS

```swift
func imageBrowser(_ aBrowser: IKImageBrowserView!, cellWasRightClickedAt index: Int, with event: NSEvent!)
```

## Parameters

- `aBrowser`: An image browser view.
- `index`: The index of the cell.
- `event`: The event that invoked the method.

## Discussion

This method signals that the user either right-clicked an item in the browser or left-clicked the item with the Alt key pressed. You can implement this method if you want to perform custom tasks at that time.
