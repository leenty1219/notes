---
title: "sharedItemContentType"
path: /documentation/corespotlight/cssearchableitemattributeset/shareditemcontenttype
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/shareditemcontenttype
kind: property
module: Core Spotlight
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, visionOS 1.0+"
---

# sharedItemContentType

*Instance Property*

The file type of the item to enable the user to share items from Spotlight.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, visionOS 1.0+

```swift
var sharedItemContentType: UTType? { get set }
```

## Discussion

Core Spotlight uses this property to determine the correct type identifier to pass to the [`fileURL(for:itemIdentifier:typeIdentifier:inPlace:)`](../cssearchableindexdelegate/fileurl(for_itemidentifier_typeidentifier_inplace_)~fb71d0.md) method.

Spotlight enables sharing the item even if your app doesn’t set sharedItemContentType, but does support drag and drop for URL-backed types. Similarly, Spotlight enables copying items if your app supports drag and drop of Core Spotlight items.

## See Also

### Describing supporting actions

- [`actionIdentifiers`](actionidentifiers.md) — The identifiers that specify custom actions the app supports for the item.
- [`supportsNavigation`](supportsnavigation.md) — A value that indicates whether the item contains information sufficient to provide navigation to the location it represents.
- [`supportsPhoneCall`](supportsphonecall.md) — A value that indicates whether the item contains information sufficient to allow a phone call to a number associated with the item.
- [`CSActionIdentifier`](../csactionidentifier.md) — A key that specifies the action’s identifier in a user activity.
