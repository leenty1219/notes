---
title: "imageBrowser(_:removeItemsAt:)"
path: /documentation/objectivec/nsobject-swift.class/imagebrowser(_:removeitemsat:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/imagebrowser(_:removeitemsat:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# imageBrowser(_:removeItemsAt:)

*Instance Method*

Signals that a remove operation should be applied to the specified items.

**Availability:** macOS

```swift
func imageBrowser(_ aBrowser: IKImageBrowserView!, removeItemsAt indexes: IndexSet!)
```

## Parameters

- `aBrowser`: An image browser view.
- `indexes`: The indexes of the items that should be removed.

## Discussion

This method is optional. It is invoked by the image browser after  Image Kit determines  that a remove operation should be applied. In response, the data source should update itself by removing the specified items.
