---
title: "legibleMenuControllerDidRequestStoppingSubtitleCaptionPreview(_:)"
path: /documentation/avkit/avlegiblemediaoptionsmenucontroller/delegate-swift.protocol/legiblemenucontrollerdidrequeststoppingsubtitlecaptionpreview(_:)
url: https://developer.apple.com/documentation/avkit/avlegiblemediaoptionsmenucontroller/delegate-swift.protocol/legiblemenucontrollerdidrequeststoppingsubtitlecaptionpreview(_:)
kind: method
module: AVKit
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+"
---

# legibleMenuControllerDidRequestStoppingSubtitleCaptionPreview(_:)

*Instance Method*

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+

```swift
optional func legibleMenuControllerDidRequestStoppingSubtitleCaptionPreview(_ menuController: AVLegibleMediaOptionsMenuController)
```

## Parameters

- `menuController`: The legible options menu controller.

## Discussion

Called when the caption preview should be hidden

The client should hide any active caption preview.

## See Also

### Responding to menu changes

- [`legibleMenuController(_:didChange:)`](legiblemenucontroller(__didchange_)~815d50.md)
- [`legibleMenuController(_:didRequestCaptionPreviewForProfileID:)`](legiblemenucontroller(__didrequestcaptionpreviewforprofileid_)~8bb323.md)
