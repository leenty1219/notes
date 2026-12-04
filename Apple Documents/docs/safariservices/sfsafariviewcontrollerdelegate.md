---
title: "SFSafariViewControllerDelegate"
path: /documentation/safariservices/sfsafariviewcontrollerdelegate
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontrollerdelegate
kind: protocol
module: Safari Services
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+"
---

# SFSafariViewControllerDelegate

*Protocol*

A protocol used to implement custom event handling for a Safari view controller.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+

```swift
protocol SFSafariViewControllerDelegate : NSObjectProtocol
```

## Overview

For more information about the `SFSafariViewController` class, see [`SFSafariViewController`](sfsafariviewcontroller.md).

## Topics

### Working with the View Controller

- [`safariViewController(_:didCompleteInitialLoad:)`](sfsafariviewcontrollerdelegate/safariviewcontroller(__didcompleteinitialload_)~7ea71d.md) — Tells the delegate that the initial URL load completed.
- [`safariViewController(_:activityItemsFor:title:)`](sfsafariviewcontrollerdelegate/safariviewcontroller(__activityitemsfor_title_)~2ad005.md) — Tells the delegate that the user tapped an Action button.
- [`safariViewControllerDidFinish(_:)`](sfsafariviewcontrollerdelegate/safariviewcontrollerdidfinish(__)~ef6b04.md) — Tells the delegate that the user dismissed the view.
- [`safariViewController(_:excludedActivityTypesFor:title:)`](sfsafariviewcontrollerdelegate/safariviewcontroller(__excludedactivitytypesfor_title_)~9e9e72.md)

### Instance Methods

- [`safariViewController(_:initialLoadDidRedirectTo:)`](sfsafariviewcontrollerdelegate/safariviewcontroller(__initialloaddidredirectto_)~1d5cda.md)
- [`safariViewControllerWillOpenInBrowser(_:)`](sfsafariviewcontrollerdelegate/safariviewcontrollerwillopeninbrowser(__)~a602d9.md)

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Responding to View Controller Interaction

- [`delegate`](sfsafariviewcontroller/delegate.md) — An object that provides behavior for the Safari view controller’s Done and Action buttons.
