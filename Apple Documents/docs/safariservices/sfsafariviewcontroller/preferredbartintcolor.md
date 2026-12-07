---
title: "preferredBarTintColor"
path: /documentation/safariservices/sfsafariviewcontroller/preferredbartintcolor
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontroller/preferredbartintcolor
kind: property
module: Safari Services
platforms: "iOS 10.0+ (deprecated 26.0), iPadOS 10.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0)"
---

# preferredBarTintColor

*Instance Property*

The color to tint the background of the navigation bar and the toolbar.

**Availability:** iOS 10.0+ (deprecated 26.0), iPadOS 10.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0)

```swift
var preferredBarTintColor: UIColor? { get set }
```

## Discussion

This color preference is ignored if the view controller is in Private Browsing mode or displaying an antiphishing warning. After the view controller is presented, changes made are not reflected.

## See Also

### Configuring the View Controller

- [`configuration`](configuration-swift.property.md) — A copy of the Safari view controller’s initialized configuration.
- [`dismissButtonStyle`](dismissbuttonstyle-swift.property.md) — The style of dismiss button to use in the navigation bar to close the Safari view controller.
- [`SFSafariViewController.DismissButtonStyle`](dismissbuttonstyle-swift.enum.md)
- [`preferredControlTintColor`](preferredcontroltintcolor.md) — The color to tint the control buttons on the navigation bar and the toolbar. *(deprecated)*
