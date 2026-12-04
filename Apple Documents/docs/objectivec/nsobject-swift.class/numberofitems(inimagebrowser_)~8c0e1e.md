---
title: "numberOfItems(inImageBrowser:)"
path: /documentation/objectivec/nsobject-swift.class/numberofitems(inimagebrowser:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/numberofitems(inimagebrowser:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# numberOfItems(inImageBrowser:)

*Instance Method*

Returns the number of records managed by the data source object.

**Availability:** macOS

```swift
func numberOfItems(inImageBrowser aBrowser: IKImageBrowserView!) -> Int
```

## Parameters

- `aBrowser`: An image browser view.

## Return Value

The number of records managed by the image browser view.

## Discussion

Your data source must implement this method. An  [`IKImageView`](../../quartz/ikimageview.md) object uses this method to determine how many cells it should create and display.
