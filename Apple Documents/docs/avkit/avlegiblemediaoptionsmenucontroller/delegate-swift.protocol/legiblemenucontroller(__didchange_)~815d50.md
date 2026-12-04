---
title: "legibleMenuController(_:didChange:)"
path: /documentation/avkit/avlegiblemediaoptionsmenucontroller/delegate-swift.protocol/legiblemenucontroller(_:didchange:)
url: https://developer.apple.com/documentation/avkit/avlegiblemediaoptionsmenucontroller/delegate-swift.protocol/legiblemenucontroller(_:didchange:)
kind: method
module: AVKit
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+"
---

# legibleMenuController(_:didChange:)

*Instance Method*

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+

```swift
optional func legibleMenuController(_ menuController: AVLegibleMediaOptionsMenuController, didChange state: AVLegibleMediaOptionsMenuState)
```

## Parameters

- `menuController`: The legible options menu controller.
- `state`: The new menu state.

## Discussion

Tells the delegate, when legible media options menu state changes.

## See Also

### Responding to menu changes

- [`legibleMenuController(_:didRequestCaptionPreviewForProfileID:)`](legiblemenucontroller(__didrequestcaptionpreviewforprofileid_)~8bb323.md)
- [`legibleMenuControllerDidRequestStoppingSubtitleCaptionPreview(_:)`](legiblemenucontrollerdidrequeststoppingsubtitlecaptionpreview(__)~0f2f0a.md)
