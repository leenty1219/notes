---
title: "imageBrowserSelectionDidChange(_:)"
path: /documentation/objectivec/nsobject-swift.class/imagebrowserselectiondidchange(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/imagebrowserselectiondidchange(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# imageBrowserSelectionDidChange(_:)

*Instance Method*

Performs custom tasks when the selection changes.

**Availability:** macOS

```swift
func imageBrowserSelectionDidChange(_ aBrowser: IKImageBrowserView!)
```

## Parameters

- `aBrowser`: An image browser view.

## Discussion

This method signals that the user changes the selection in the image browser view. You can implement this method if you want to perform custom tasks at that time.
