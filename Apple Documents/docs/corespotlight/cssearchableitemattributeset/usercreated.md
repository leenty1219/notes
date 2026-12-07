---
title: "userCreated"
path: /documentation/corespotlight/cssearchableitemattributeset/usercreated
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/usercreated
kind: property
module: Core Spotlight
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# userCreated

*Instance Property*

A value that indicates the user created the item.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
var userCreated: NSNumber? { get set }
```

## Discussion

Examples of items to set this property on include notes and documents that the user creates or modifies.

## See Also

### Describing user involvement

- [`userCurated`](usercurated.md) — A value that indicates the user selected the item.
- [`userOwned`](userowned.md) — A value that indicates the user purchased or owns the item.
