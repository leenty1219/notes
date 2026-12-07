---
title: "previewImageHandler"
path: /documentation/foundation/nsitemprovider/previewimagehandler
url: https://developer.apple.com/documentation/foundation/nsitemprovider/previewimagehandler
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# previewImageHandler

*Instance Property*

The custom preview image handler block for the item provider.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var previewImageHandler: NSItemProvider.LoadHandler? { get set }
```

## Discussion

In your image handler block, return an [`NSURL`](../nsurl.md) object that specifies a file, or return an [`NSData`](../nsdata.md) object.

## See Also

### Loading a preview image

- [`loadPreviewImage(options:completionHandler:)`](loadpreviewimage(options_completionhandler_)~5b9c79.md) — Loads the preview image for the item that the item provider represents.
