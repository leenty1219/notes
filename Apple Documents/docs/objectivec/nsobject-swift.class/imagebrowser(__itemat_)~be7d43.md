---
title: "imageBrowser(_:itemAt:)"
path: /documentation/objectivec/nsobject-swift.class/imagebrowser(_:itemat:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/imagebrowser(_:itemat:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# imageBrowser(_:itemAt:)

*Instance Method*

Returns an object for the item in an image browser view that corresponds to the specified index.

**Availability:** macOS

```swift
func imageBrowser(_ aBrowser: IKImageBrowserView!, itemAt index: Int) -> Any!
```

## Parameters

- `aBrowser`: An image browser view.
- `index`: The index of the item you want to retrieve.

## Return Value

An `IKImageBrowserItem` object.

## Discussion

Your data source must implement this method. The returned object must implement the required methods of the IKImageBrowserItem protocol.
