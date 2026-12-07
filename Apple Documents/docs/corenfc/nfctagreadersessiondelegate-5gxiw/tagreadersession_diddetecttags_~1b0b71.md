---
title: "tagReaderSession:didDetectTags:"
path: /documentation/corenfc/nfctagreadersessiondelegate-5gxiw/tagreadersession:diddetecttags:
url: https://developer.apple.com/documentation/corenfc/nfctagreadersessiondelegate-5gxiw/tagreadersession:diddetecttags:
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# tagReaderSession:didDetectTags:

*Instance Method*

Tells the delegate that the session detected NFC tags.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```occ
- (void) tagReaderSession:(NFCTagReaderSession *) session didDetectTags:(NSArray<__kindof id<NFCTag>> *) tags;
```

## Parameters

- `session`: The session that detected the tags.
- `tags`: An array of NFC tags detected by the session.

## Discussion

The polling options specified when creating an [`NFCTagReaderSession`](../nfctagreadersession.md) object determine the types of tags that the session can detect.
