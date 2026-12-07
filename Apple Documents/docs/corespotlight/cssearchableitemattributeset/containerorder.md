---
title: "containerOrder"
path: /documentation/corespotlight/cssearchableitemattributeset/containerorder
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/containerorder
kind: property
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# containerOrder

*Instance Property*

The order of the item within the container.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
var containerOrder: NSNumber? { get set }
```

## Discussion

For example, if the container represents a series of books, this property specifies the order in which the books should be read.

## See Also

### Describing containment

- [`containerDisplayName`](containerdisplayname.md) — A localized string that specifies the name of a container to which the item belongs, suitable to display in the user interface.
- [`containerIdentifier`](containeridentifier.md) — The identifier of the container to which the item belongs.
- [`containerTitle`](containertitle.md) — The title of the container to which the item belongs.
