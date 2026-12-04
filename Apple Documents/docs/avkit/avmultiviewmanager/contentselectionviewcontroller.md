---
title: "contentSelectionViewController"
path: /documentation/avkit/avmultiviewmanager/contentselectionviewcontroller
url: https://developer.apple.com/documentation/avkit/avmultiviewmanager/contentselectionviewcontroller
kind: property
module: AVKit
platforms: "visionOS 2.0+"
---

# contentSelectionViewController

*Instance Property*

A view controller that presents a user interface to select additional video content to display.

**Availability:** visionOS 2.0+

```swift
@MainActor final var contentSelectionViewController: AVContentSelectionViewController? { get set }
```

## Discussion

Implement this property to add custom user interface elements. The primary role of this interface is to provide a way for people to add videos.

## See Also

### Providing additional UI

- [`AVContentSelectionViewController`](../avcontentselectionviewcontroller.md) — A view controller for providing additional UI to the multiview experience.
