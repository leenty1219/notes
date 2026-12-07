---
title: "imageBrowser(_:moveItemsAt:to:)"
path: /documentation/objectivec/nsobject-swift.class/imagebrowser(_:moveitemsat:to:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/imagebrowser(_:moveitemsat:to:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# imageBrowser(_:moveItemsAt:to:)

*Instance Method*

Signals that the specified items should be moved to the specified destination.

**Availability:** macOS

```swift
func imageBrowser(_ aBrowser: IKImageBrowserView!, moveItemsAt indexes: IndexSet!, to destinationIndex: Int) -> Bool
```

## Parameters

- `aBrowser`: An image browser view.
- `indexes`: The indexes of the items that should be reordered.
- `destinationIndex`: The starting index of the destination the items should be moved to.

## Return Value

[`YES`](../yes.md) if successful; [`NO`](../no.md) otherwise.

## Discussion

This method is optional. It is invoked by the image browser view after  Image Kit determines  that a reordering operation should be applied. The data source should update itself by reordering its elements.

## See Also

### Related Documentation

- [`setAllowsReordering(_:)`](../../quartz/ikimagebrowserview/setallowsreordering(__)~39cfc1.md) — Controls whether the user can reorder items.
