---
title: "predictedEndTranslation"
path: /documentation/swiftui/draggesture/value/predictedendtranslation
url: https://developer.apple.com/documentation/swiftui/draggesture/value/predictedendtranslation
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# predictedEndTranslation

*Instance Property*

A prediction, based on the current drag velocity, of what the final translation will be if dragging stopped now.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
var predictedEndTranslation: CGSize { get }
```

## See Also

### Getting 2D position

- [`startLocation`](startlocation.md) — The location of the drag gesture’s first event.
- [`location`](location.md) — The location of the drag gesture’s current event.
- [`predictedEndLocation`](predictedendlocation.md) — A prediction, based on the current drag velocity, of where the final location will be if dragging stopped now.
- [`translation`](translation.md) — The total translation from the start of the drag gesture to the current event of the drag gesture.
