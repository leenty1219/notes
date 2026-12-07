---
title: "imageBrowser(_:backgroundWasRightClickedWith:)"
path: /documentation/objectivec/nsobject-swift.class/imagebrowser(_:backgroundwasrightclickedwith:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/imagebrowser(_:backgroundwasrightclickedwith:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# imageBrowser(_:backgroundWasRightClickedWith:)

*Instance Method*

Performs custom tasks when the user right-clicks the image browser view background.

**Availability:** macOS

```swift
func imageBrowser(_ aBrowser: IKImageBrowserView!, backgroundWasRightClickedWith event: NSEvent!)
```

## Parameters

- `aBrowser`: An image browser view.
- `event`: The event that invoked the method.

## Discussion

This method signals  that the user either right-clicked the background or left-clicked it with the Alt key pressed. You can implement this method if you want to perform custom tasks at that time.
