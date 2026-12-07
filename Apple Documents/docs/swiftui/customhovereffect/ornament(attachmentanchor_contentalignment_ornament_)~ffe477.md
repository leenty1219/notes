---
title: "ornament(attachmentAnchor:contentAlignment:ornament:)"
path: /documentation/swiftui/customhovereffect/ornament(attachmentanchor:contentalignment:ornament:)
url: https://developer.apple.com/documentation/swiftui/customhovereffect/ornament(attachmentanchor:contentalignment:ornament:)
kind: method
module: SwiftUI
platforms: "visionOS 26.0+"
---

# ornament(attachmentAnchor:contentAlignment:ornament:)

*Type Method*

Presents an ornament on hover.

**Availability:** visionOS 26.0+

```swift
nonisolated static func ornament<Content>(attachmentAnchor: OrnamentAttachmentAnchor, contentAlignment: Alignment3D = .center, @ContentBuilder ornament: () -> Content) -> OrnamentHoverEffect<Content> where Self == OrnamentHoverEffect<Content>, Content : View
```

## Parameters

- `attachmentAnchor`: The positioning anchor that defines the attachment point of the ornament.
- `contentAlignment`: The alignment of the ornament with its attachment anchor.
- `ornament`: The content of the ornament.

## Discussion

Use this method to show an ornament at the specified position when the view is hovered. The ornament will be shown with the default fade animation.
