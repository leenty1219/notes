---
title: "dismissButtonStyle"
path: /documentation/safariservices/sfsafariviewcontroller/dismissbuttonstyle-swift.property
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontroller/dismissbuttonstyle-swift.property
kind: property
module: Safari Services
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# dismissButtonStyle

*Instance Property*

The style of dismiss button to use in the navigation bar to close the Safari view controller.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
var dismissButtonStyle: SFSafariViewController.DismissButtonStyle { get set }
```

## Discussion

The Safari view controller sets dismissButtonStyle to [`SFSafariViewController.DismissButtonStyle.close`](dismissbuttonstyle-swift.enum/close.md) during initialization, displaying “xmark” icon by default. You can use other values such as [`SFSafariViewController.DismissButtonStyle.done`](dismissbuttonstyle-swift.enum/done.md) to show “checkmark” icon to provide consistency with your app.

## See Also

### Configuring the View Controller

- [`configuration`](configuration-swift.property.md) — A copy of the Safari view controller’s initialized configuration.
- [`SFSafariViewController.DismissButtonStyle`](dismissbuttonstyle-swift.enum.md)
- [`preferredBarTintColor`](preferredbartintcolor.md) — The color to tint the background of the navigation bar and the toolbar. *(deprecated)*
- [`preferredControlTintColor`](preferredcontroltintcolor.md) — The color to tint the control buttons on the navigation bar and the toolbar. *(deprecated)*
