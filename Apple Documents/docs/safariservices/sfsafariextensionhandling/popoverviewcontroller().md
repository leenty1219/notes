---
title: "popoverViewController()"
path: /documentation/safariservices/sfsafariextensionhandling/popoverviewcontroller()
url: https://developer.apple.com/documentation/safariservices/sfsafariextensionhandling/popoverviewcontroller()
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# popoverViewController()

*Instance Method*

Asks the handler to provide a popover view controller for display.

**Availability:** macOS 10.12+

```swift
optional func popoverViewController() -> SFSafariExtensionViewController
```

## Return Value

The app extension’s popover view controller.

## Mentioned in

- [Adjusting settings for a toolbar item](../adjusting-settings-for-a-toolbar-item.md)

## See Also

### Working with Popovers

- [`popoverWillShow(in:)`](popoverwillshow(in_)~79d9e2.md) — Tells the handler that the app extension’s popover is about to be opened.
- [`popoverDidClose(in:)`](popoverdidclose(in_)~87a7e7.md) — Tells the handler that the app extension’s popover was closed.
