---
title: "setToolbarItemsNeedUpdate()"
path: /documentation/safariservices/sfsafariapplication/settoolbaritemsneedupdate()
url: https://developer.apple.com/documentation/safariservices/sfsafariapplication/settoolbaritemsneedupdate()
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# setToolbarItemsNeedUpdate()

*Type Method*

Updates the enabled states and badges of toolbar items.

**Availability:** macOS 10.12+

```swift
class func setToolbarItemsNeedUpdate()
```

## Discussion

This method calls the [`validateToolbarItem(in:validationHandler:)`](../sfsafariextensionhandling/validatetoolbaritem(in_validationhandler_)~87b2a0.md) method on the extension’s principal object for each open window. See [`SFSafariExtensionHandling`](../sfsafariextensionhandling.md).
