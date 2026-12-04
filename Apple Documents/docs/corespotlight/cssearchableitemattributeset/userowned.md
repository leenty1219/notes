---
title: "userOwned"
path: /documentation/corespotlight/cssearchableitemattributeset/userowned
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/userowned
kind: property
module: Core Spotlight
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# userOwned

*Instance Property*

A value that indicates the user purchased or owns the item.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
var userOwned: NSNumber? { get set }
```

## Discussion

Examples of items to set this property on include songs and movies the user purchases.

## See Also

### Describing user involvement

- [`userCreated`](usercreated.md) — A value that indicates the user created the item.
- [`userCurated`](usercurated.md) — A value that indicates the user selected the item.
