---
title: "popoverWillShow(in:)"
path: /documentation/safariservices/sfsafariextensionhandling/popoverwillshow(in:)
url: https://developer.apple.com/documentation/safariservices/sfsafariextensionhandling/popoverwillshow(in:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# popoverWillShow(in:)

*Instance Method*

Tells the handler that the app extension’s popover is about to be opened.

**Availability:** macOS 10.12+

```swift
optional func popoverWillShow(in window: SFSafariWindow)
```

## Parameters

- `window`: The window to display the popover in.

## Mentioned in

- [Adjusting settings for a toolbar item](../adjusting-settings-for-a-toolbar-item.md)

## Discussion

This method is called when a popover associated with the app extension is triggered.

## See Also

### Working with Popovers

- [`popoverViewController()`](popoverviewcontroller().md) — Asks the handler to provide a popover view controller for display.
- [`popoverDidClose(in:)`](popoverdidclose(in_)~87a7e7.md) — Tells the handler that the app extension’s popover was closed.
