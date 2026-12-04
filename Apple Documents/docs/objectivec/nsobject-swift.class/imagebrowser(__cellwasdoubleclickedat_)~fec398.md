---
title: "imageBrowser(_:cellWasDoubleClickedAt:)"
path: /documentation/objectivec/nsobject-swift.class/imagebrowser(_:cellwasdoubleclickedat:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/imagebrowser(_:cellwasdoubleclickedat:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# imageBrowser(_:cellWasDoubleClickedAt:)

*Instance Method*

Performs custom tasks when the user double-clicks an item in the image browser view.

**Availability:** macOS

```swift
func imageBrowser(_ aBrowser: IKImageBrowserView!, cellWasDoubleClickedAt index: Int)
```

## Parameters

- `aBrowser`: An image browser view.
- `index`: The index of the cell.

## Discussion

This method signals that the user double-clicked an item in the image browser view. You can implement this method if you want to perform custom tasks at that time.
