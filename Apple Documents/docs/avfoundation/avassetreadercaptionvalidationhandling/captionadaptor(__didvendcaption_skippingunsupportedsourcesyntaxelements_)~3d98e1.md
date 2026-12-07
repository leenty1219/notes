---
title: "captionAdaptor(_:didVendCaption:skippingUnsupportedSourceSyntaxElements:)"
path: /documentation/avfoundation/avassetreadercaptionvalidationhandling/captionadaptor(_:didvendcaption:skippingunsupportedsourcesyntaxelements:)
url: https://developer.apple.com/documentation/avfoundation/avassetreadercaptionvalidationhandling/captionadaptor(_:didvendcaption:skippingunsupportedsourcesyntaxelements:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# captionAdaptor(_:didVendCaption:skippingUnsupportedSourceSyntaxElements:)

*Instance Method*

Tells the delegate that the adaptor ignored one or more syntax elements when it created the caption object.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
optional func captionAdaptor(_ adaptor: AVAssetReaderOutputCaptionAdaptor, didVendCaption caption: AVCaption, skippingUnsupportedSourceSyntaxElements syntaxElements: [String])
```

## Parameters

- `adaptor`: The adaptor object.
- `caption`: The vended caption.
- `syntaxElements`: The array of unsupported syntax elements that the adaptor object skipped.
