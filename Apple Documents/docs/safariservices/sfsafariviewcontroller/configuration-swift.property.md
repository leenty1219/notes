---
title: "configuration"
path: /documentation/safariservices/sfsafariviewcontroller/configuration-swift.property
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontroller/configuration-swift.property
kind: property
module: Safari Services
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# configuration

*Instance Property*

A copy of the Safari view controller’s initialized configuration.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
@NSCopying var configuration: SFSafariViewController.Configuration { get }
```

## Discussion

See [`SFSafariViewController.Configuration`](configuration-swift.class.md) for configuration properties.

## See Also

### Configuring the View Controller

- [`dismissButtonStyle`](dismissbuttonstyle-swift.property.md) — The style of dismiss button to use in the navigation bar to close the Safari view controller.
- [`SFSafariViewController.DismissButtonStyle`](dismissbuttonstyle-swift.enum.md)
- [`preferredBarTintColor`](preferredbartintcolor.md) — The color to tint the background of the navigation bar and the toolbar. *(deprecated)*
- [`preferredControlTintColor`](preferredcontroltintcolor.md) — The color to tint the control buttons on the navigation bar and the toolbar. *(deprecated)*
