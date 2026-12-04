---
title: "contextMenuItemSelected(withCommand:in:userInfo:)"
path: /documentation/safariservices/sfsafariextensionhandling/contextmenuitemselected(withcommand:in:userinfo:)
url: https://developer.apple.com/documentation/safariservices/sfsafariextensionhandling/contextmenuitemselected(withcommand:in:userinfo:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# contextMenuItemSelected(withCommand:in:userInfo:)

*Instance Method*

A method the system calls when a user selects one of the app extension’s context menu items.

**Availability:** macOS 10.12+

```swift
optional func contextMenuItemSelected(withCommand command: String, in page: SFSafariPage, userInfo: [String : Any]? = nil)
```

## Parameters

- `command`: The command that is associated with the selected context menu item specified in `Info.plist`.
- `page`: The page where the context menu item was selected.
- `userInfo`: Optional message content. If specified, the dictionary’s value objects conform to the W3C standard for safe passing of structured data, such as Boolean objects, numeric values, strings, and arrays.

## Mentioned in

- [Adjusting settings for contextual menu items](../adjusting-settings-for-contextual-menu-items.md)

## See Also

### Responding to Context Menu Selections

- [`validateContextMenuItem(withCommand:in:userInfo:validationHandler:)`](validatecontextmenuitem(withcommand_in_userinfo_validationhandler_)~0de21b.md) — Validates whether a particular contextual menu item should be displayed.
