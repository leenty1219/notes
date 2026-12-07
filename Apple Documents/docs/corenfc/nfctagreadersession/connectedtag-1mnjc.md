---
title: "connectedTag"
path: /documentation/corenfc/nfctagreadersession/connectedtag-1mnjc
url: https://developer.apple.com/documentation/corenfc/nfctagreadersession/connectedtag-1mnjc
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# connectedTag

*Instance Property*

The tag connected to the reader session.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```occ
@property (nonatomic, retain, readonly, nullable) id<NFCTag> connectedTag;
```

## See Also

### Connecting to a Tag

- [`connectToTag:completionHandler:`](connecttotag_completionhandler_~8a976c.md) — Connects the reader session to a tag and activates that tag.
