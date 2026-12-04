---
title: "delegate"
path: /documentation/safariservices/sfsafariviewcontroller/delegate
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontroller/delegate
kind: property
module: Safari Services
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+"
---

# delegate

*Instance Property*

An object that provides behavior for the Safari view controller’s Done and Action buttons.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+

```swift
weak var delegate: (any SFSafariViewControllerDelegate)? { get set }
```

## Discussion

Provide a [`SFSafariViewControllerDelegate`](../sfsafariviewcontrollerdelegate.md) object to respond to the Done and Action buttons.

## See Also

### Responding to View Controller Interaction

- [`SFSafariViewControllerDelegate`](../sfsafariviewcontrollerdelegate.md) — A protocol used to implement custom event handling for a Safari view controller.
