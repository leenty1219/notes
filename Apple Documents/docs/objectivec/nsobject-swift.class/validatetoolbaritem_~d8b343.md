---
title: "validateToolbarItem:"
path: /documentation/objectivec/nsobject-swift.class/validatetoolbaritem:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/validatetoolbaritem:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.0+ (deprecated 11.0)"
---

# validateToolbarItem:

*Instance Method*

If this method is implemented and returns `false`, NSToolbar will disable `theItem`; returning `true` causes `theItem` to be enabled.

**Availability:** macOS 10.0+ (deprecated 11.0)

```occ
- (BOOL) validateToolbarItem:(NSToolbarItem *) item;
```

## Discussion

NSToolbar only calls this method for image items.

> **Note**
>
>  [`validateToolbarItem:`](validatetoolbaritem_~d8b343.md) is called very frequently, so it must be efficient.

If the receiver is the `target` for the actions of multiple toolbar items, it’s necessary to determine which toolbar item `theItem` refers to by testing the `itemIdentifier`.

```objc
-(BOOL)validateToolbarItem:(NSToolbarItem *)toolbarItem
{
    BOOL enable = NO;
    if ([[toolbarItem itemIdentifier] isEqual:SaveDocToolbarItemIdentifier]) {
        // We will return YES (enable the save item)
        // only when the document is dirty and needs saving
        enable = [self isDocumentEdited];
    } else if ([[toolbarItem itemIdentifier] isEqual:NSToolbarPrintItemIdentifier]) {
        // always enable print for this window
        enable = YES;
    }
    return enable;
}
```

## See Also

### Related Documentation

- [`validateVisibleItems()`](../../appkit/nstoolbar/validatevisibleitems().md) — Validates the toolbar’s visible items during a window update.
- [`action`](../../appkit/nstoolbaritem/action.md) — The action method to call when someone clicks on the toolbar item.
- [`target`](../../appkit/nstoolbaritem/target.md) — The object that defines the action method the toolbar item calls when clicked.
- [Toolbar Programming Topics for Cocoa](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Toolbars/Toolbars.html#//apple_ref/doc/uid/10000109i)
- [`validate()`](../../appkit/nstoolbaritem/validate().md) — Validates the toolbar item’s menu and its ability to perfrom its action.
