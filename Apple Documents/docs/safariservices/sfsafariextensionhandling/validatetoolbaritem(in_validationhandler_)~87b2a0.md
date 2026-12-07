---
title: "validateToolbarItem(in:validationHandler:)"
path: /documentation/safariservices/sfsafariextensionhandling/validatetoolbaritem(in:validationhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafariextensionhandling/validatetoolbaritem(in:validationhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# validateToolbarItem(in:validationHandler:)

*Instance Method*

Determines if a toolbar menu item should be enabled or have badge text when browser state changes.

**Availability:** macOS 10.12+

```swift
optional func validateToolbarItem(in window: SFSafariWindow, validationHandler: @escaping (Bool, String) -> Void)
```

## Parameters

- `window`: The window containing the clicked toolbar item.
- `validationHandler`: A code block used to set the state of the toolbar item.

## Mentioned in

- [Adjusting settings for a toolbar item](../adjusting-settings-for-a-toolbar-item.md)

## Discussion

This method is called by the [`setToolbarItemsNeedUpdate()`](../sfsafariapplication/settoolbaritemsneedupdate().md) method or when Safari’s state changes in a way that may affect the toolbar item’s enabled or badge state. Your handler should decide whether the toolbar menu should be enabled and whether it should have any badge text, and then call the `validationHandler` block to update the toolbar item state.

## See Also

### Working with Toolbar Items

- [`toolbarItemClicked(in:)`](toolbaritemclicked(in_)~31d6c3.md) — A method the system calls when a user clicks a toolbar item associated with the app extension.
