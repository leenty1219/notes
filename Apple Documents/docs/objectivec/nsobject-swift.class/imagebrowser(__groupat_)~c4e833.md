---
title: "imageBrowser(_:groupAt:)"
path: /documentation/objectivec/nsobject-swift.class/imagebrowser(_:groupat:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/imagebrowser(_:groupat:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# imageBrowser(_:groupAt:)

*Instance Method*

Returns the group at the specified index.

**Availability:** macOS

```swift
func imageBrowser(_ aBrowser: IKImageBrowserView!, groupAt index: Int) -> [AnyHashable : Any]!
```

## Parameters

- `aBrowser`: An image browser view.
- `index`: The index of the group you want to retrieve.

## Return Value

A dictionary that defines the group. The keys in this dictionary can be any of the following constants: [`IKImageBrowserGroupStyleKey`](../../quartz/ikimagebrowsergroupstylekey.md), [`IKImageBrowserGroupBackgroundColorKey`](../../quartz/ikimagebrowsergroupbackgroundcolorkey.md), [`IKImageBrowserGroupTitleKey`](../../quartz/ikimagebrowsergrouptitlekey.md), and [`IKImageBrowserGroupRangeKey`](../../quartz/ikimagebrowsergrouprangekey.md). For more information on these constants, see [`IKImageBrowserView`](../../quartz/ikimagebrowserview.md).

## Discussion

This method is optional.
