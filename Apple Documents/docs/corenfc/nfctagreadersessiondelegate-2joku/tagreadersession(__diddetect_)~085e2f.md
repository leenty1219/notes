---
title: "tagReaderSession(_:didDetect:)"
path: /documentation/corenfc/nfctagreadersessiondelegate-2joku/tagreadersession(_:diddetect:)
url: https://developer.apple.com/documentation/corenfc/nfctagreadersessiondelegate-2joku/tagreadersession(_:diddetect:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+"
---

# tagReaderSession(_:didDetect:)

*Instance Method*

Tells the delegate that the session detected NFC tags.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+

```swift
func tagReaderSession(_ session: NFCTagReaderSession, didDetect tags: [NFCTag])
```

## Parameters

- `session`: The session that detected the tags.
- `tags`: An array of NFC tags detected by the session.

## Discussion

The polling options specified when creating an [`NFCTagReaderSession`](../nfctagreadersession.md) object determine the types of tags that the session can detect.
