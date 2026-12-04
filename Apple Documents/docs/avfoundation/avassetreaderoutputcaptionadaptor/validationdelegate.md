---
title: "validationDelegate"
path: /documentation/avfoundation/avassetreaderoutputcaptionadaptor/validationdelegate
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutputcaptionadaptor/validationdelegate
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# validationDelegate

*Instance Property*

A delegate object that handles callbacks to the caption adaptor.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
weak var validationDelegate: (any AVAssetReaderCaptionValidationHandling)? { get set }
```

## See Also

### Managing the validation delegate

- [`AVAssetReaderCaptionValidationHandling`](../avassetreadercaptionvalidationhandling.md) — A protocol that defines the methods for caption validation events.
