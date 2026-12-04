---
title: "popoverDidClose(in:)"
path: /documentation/safariservices/sfsafariextensionhandling/popoverdidclose(in:)
url: https://developer.apple.com/documentation/safariservices/sfsafariextensionhandling/popoverdidclose(in:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# popoverDidClose(in:)

*Instance Method*

Tells the handler that the app extension’s popover was closed.

**Availability:** macOS 10.12+

```swift
optional func popoverDidClose(in window: SFSafariWindow)
```

## Parameters

- `window`: The window that displayed the popover.

## Mentioned in

- [Adjusting settings for a toolbar item](../adjusting-settings-for-a-toolbar-item.md)

## See Also

### Working with Popovers

- [`popoverViewController()`](popoverviewcontroller().md) — Asks the handler to provide a popover view controller for display.
- [`popoverWillShow(in:)`](popoverwillshow(in_)~79d9e2.md) — Tells the handler that the app extension’s popover is about to be opened.
