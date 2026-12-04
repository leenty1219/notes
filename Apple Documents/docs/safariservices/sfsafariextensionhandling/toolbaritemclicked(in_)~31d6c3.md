---
title: "toolbarItemClicked(in:)"
path: /documentation/safariservices/sfsafariextensionhandling/toolbaritemclicked(in:)
url: https://developer.apple.com/documentation/safariservices/sfsafariextensionhandling/toolbaritemclicked(in:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# toolbarItemClicked(in:)

*Instance Method*

A method the system calls when a user clicks a toolbar item associated with the app extension.

**Availability:** macOS 10.12+

```swift
optional func toolbarItemClicked(in window: SFSafariWindow)
```

## Parameters

- `window`: The window containing the clicked toolbar item.

## Mentioned in

- [Adjusting settings for a toolbar item](../adjusting-settings-for-a-toolbar-item.md)

## Discussion

The toolbar item can either execute a command or display a popover.

## See Also

### Working with Toolbar Items

- [`validateToolbarItem(in:validationHandler:)`](validatetoolbaritem(in_validationhandler_)~87b2a0.md) — Determines if a toolbar menu item should be enabled or have badge text when browser state changes.
