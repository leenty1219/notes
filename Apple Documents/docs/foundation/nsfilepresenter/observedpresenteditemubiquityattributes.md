---
title: "observedPresentedItemUbiquityAttributes"
path: /documentation/foundation/nsfilepresenter/observedpresenteditemubiquityattributes
url: https://developer.apple.com/documentation/foundation/nsfilepresenter/observedpresenteditemubiquityattributes
kind: property
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# observedPresentedItemUbiquityAttributes

*Instance Property*

A list of ubiquity attributes used to generate and send notifications whenever an attribute in the list changes.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
optional var observedPresentedItemUbiquityAttributes: Set<URLResourceKey> { get }
```

## Discussion

Valid attributes include the [`isUbiquitousItemKey`](../urlresourcekey/isubiquitousitemkey.md) attribute and any attribute whose name starts with `ubiquitousItem` or `ubiquitousSharedItem` (or `NSURLUbiquitousItem` or `NSURLUbiquitousSharedItem` in Objective-C).

If the property is not implemented, the system generates notifications for all the ubiquity attributes.

The system checks this property only when the file coordinator’s [`addFilePresenter(_:)`](../nsfilecoordinator/addfilepresenter(__)~d9995a.md) method is called. Make all changes to this property before calling [`addFilePresenter(_:)`](../nsfilecoordinator/addfilepresenter(__)~d9995a.md).

## See Also

### Ubiquity Change Notifications

- [`presentedItemDidChangeUbiquityAttributes(_:)`](presenteditemdidchangeubiquityattributes(__)~2a004e.md) — Tells your object that the file or file package’s ubiquity attributes have changed.
