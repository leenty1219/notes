---
title: "presentedItemDidChangeUbiquityAttributes(_:)"
path: /documentation/foundation/nsfilepresenter/presenteditemdidchangeubiquityattributes(_:)
url: https://developer.apple.com/documentation/foundation/nsfilepresenter/presenteditemdidchangeubiquityattributes(_:)
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# presentedItemDidChangeUbiquityAttributes(_:)

*Instance Method*

Tells your object that the file or file package’s ubiquity attributes have changed.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
optional func presentedItemDidChangeUbiquityAttributes(_ attributes: Set<URLResourceKey>)
```

## Parameters

- `attributes`: The set of ubiquity attributes that have changed. For information about valid ubiquity attributes, see the [`observedPresentedItemUbiquityAttributes`](observedpresenteditemubiquityattributes.md) property.

## Discussion

To specify the ubiquity attributes that trigger notifications, implement your file provider’s [`observedPresentedItemUbiquityAttributes`](observedpresenteditemubiquityattributes.md) property. If you do not implement this property, the system sends notifications when any ubiquity attribute changes.

> **Note**
>
>  Changes to the ubiquity attributes don’t typically align with [`presentedItemDidChange()`](presenteditemdidchange().md) notifications.

## See Also

### Related Documentation

- [`item(at:didChangeUbiquityAttributes:)`](../nsfilecoordinator/item(at_didchangeubiquityattributes_)~8f2ed9.md) — Tells observing file providers that the item’s ubiquity attributes have changed.

### Ubiquity Change Notifications

- [`observedPresentedItemUbiquityAttributes`](observedpresenteditemubiquityattributes.md) — A list of ubiquity attributes used to generate and send notifications whenever an attribute in the list changes.
