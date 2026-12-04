---
title: "AVAssetReaderCaptionValidationHandling"
path: /documentation/avfoundation/avassetreadercaptionvalidationhandling
url: https://developer.apple.com/documentation/avfoundation/avassetreadercaptionvalidationhandling
kind: protocol
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVAssetReaderCaptionValidationHandling

*Protocol*

A protocol that defines the methods for caption validation events.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
protocol AVAssetReaderCaptionValidationHandling : NSObjectProtocol
```

## Topics

### Validating captions

- [`captionAdaptor(_:didVendCaption:skippingUnsupportedSourceSyntaxElements:)`](avassetreadercaptionvalidationhandling/captionadaptor(__didvendcaption_skippingunsupportedsourcesyntaxelements_)~3d98e1.md) — Tells the delegate that the adaptor ignored one or more syntax elements when it created the caption object.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Managing the validation delegate

- [`validationDelegate`](avassetreaderoutputcaptionadaptor/validationdelegate.md) — A delegate object that handles callbacks to the caption adaptor.
