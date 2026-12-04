---
title: "userCurated"
path: /documentation/corespotlight/cssearchableitemattributeset/usercurated
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/usercurated
kind: property
module: Core Spotlight
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# userCurated

*Instance Property*

A value that indicates the user selected the item.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
var userCurated: NSNumber? { get set }
```

## Discussion

Examples of items to set this property on include media content the user downloads and websites or news articles the user bookmarks.

## See Also

### Describing user involvement

- [`userCreated`](usercreated.md) — A value that indicates the user created the item.
- [`userOwned`](userowned.md) — A value that indicates the user purchased or owns the item.
