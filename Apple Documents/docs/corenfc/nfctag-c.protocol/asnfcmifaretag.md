---
title: "asNFCMiFareTag"
path: /documentation/corenfc/nfctag-c.protocol/asnfcmifaretag
url: https://developer.apple.com/documentation/corenfc/nfctag-c.protocol/asnfcmifaretag
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# asNFCMiFareTag

*Instance Method*

Returns the tag as a MIFARE tag object.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```occ
- (id<NFCMiFareTag>) asNFCMiFareTag;
```

## Return Value

The tag object, if it conforms to the [`NFCMiFareTag`](../nfcmifaretag.md) protocol; otherwise, returns `nil`.

## See Also

### Getting the Tag Type

- [`type`](type.md) — The tag type.
- [`asNFCISO15693Tag`](asnfciso15693tag.md) — Returns the tag as an ISO 15693 tag object.
- [`asNFCISO7816Tag`](asnfciso7816tag.md) — Returns the tag as an ISO 7816 tag object.
- [`asNFCFeliCaTag`](asnfcfelicatag.md) — Returns the tag as a FeliCa tag object.
- [`NFCTagType`](../nfctagtype.md) — Constants that identify the type of an NFC tag.
