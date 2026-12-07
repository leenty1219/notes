---
title: "isReady"
path: /documentation/corenfc/nfcreadersessionprotocol/isready
url: https://developer.apple.com/documentation/corenfc/nfcreadersessionprotocol/isready
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# isReady

*Instance Property*

A Boolean value that indicates whether the reader session is started and ready to use.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
var isReady: Bool { get }
```

## Discussion

As soon as a reader session is successfully activated, radio-frequency discovery polling begins. When a tag is detected, [`readerSession:didDetectTags:`](../nfcreadersessiondelegate/readersession_diddetecttags_~2c1dff.md) is called.
