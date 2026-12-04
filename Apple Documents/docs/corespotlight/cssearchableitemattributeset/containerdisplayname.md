---
title: "containerDisplayName"
path: /documentation/corespotlight/cssearchableitemattributeset/containerdisplayname
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/containerdisplayname
kind: property
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# containerDisplayName

*Instance Property*

A localized string that specifies the name of a container to which the item belongs, suitable to display in the user interface.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
var containerDisplayName: String? { get set }
```

## Discussion

For example, a container display name might be the title of a series of books. When you specify the containment properties, Spotlight can treat individual items as part of an ordered set.

## See Also

### Describing containment

- [`containerIdentifier`](containeridentifier.md) — The identifier of the container to which the item belongs.
- [`containerOrder`](containerorder.md) — The order of the item within the container.
- [`containerTitle`](containertitle.md) — The title of the container to which the item belongs.
