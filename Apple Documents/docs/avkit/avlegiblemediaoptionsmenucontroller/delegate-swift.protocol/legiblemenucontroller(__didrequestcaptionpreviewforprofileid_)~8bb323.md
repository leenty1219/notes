---
title: "legibleMenuController(_:didRequestCaptionPreviewForProfileID:)"
path: /documentation/avkit/avlegiblemediaoptionsmenucontroller/delegate-swift.protocol/legiblemenucontroller(_:didrequestcaptionpreviewforprofileid:)
url: https://developer.apple.com/documentation/avkit/avlegiblemediaoptionsmenucontroller/delegate-swift.protocol/legiblemenucontroller(_:didrequestcaptionpreviewforprofileid:)
kind: method
module: AVKit
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+"
---

# legibleMenuController(_:didRequestCaptionPreviewForProfileID:)

*Instance Method*

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+

```swift
optional func legibleMenuController(_ menuController: AVLegibleMediaOptionsMenuController, didRequestCaptionPreviewForProfileID profileID: String)
```

## Parameters

- `menuController`: The legible options menu controller.
- `profileID`: MACaptionAppearance profile ID as an NSString for the caption style to preview

## Discussion

Called when a caption preview should be displayed

The client should display a caption preview using the MACaptionAppearance profile ID provided. The client is responsible for rendering and positioning the preview.

## See Also

### Responding to menu changes

- [`legibleMenuController(_:didChange:)`](legiblemenucontroller(__didchange_)~815d50.md)
- [`legibleMenuControllerDidRequestStoppingSubtitleCaptionPreview(_:)`](legiblemenucontrollerdidrequeststoppingsubtitlecaptionpreview(__)~0f2f0a.md)
