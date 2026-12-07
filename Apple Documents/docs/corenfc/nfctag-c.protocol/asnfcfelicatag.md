---
title: "asNFCFeliCaTag"
path: /documentation/corenfc/nfctag-c.protocol/asnfcfelicatag
url: https://developer.apple.com/documentation/corenfc/nfctag-c.protocol/asnfcfelicatag
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# asNFCFeliCaTag

*Instance Method*

Returns the tag as a FeliCa tag object.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```occ
- (id<NFCFeliCaTag>) asNFCFeliCaTag;
```

## Return Value

The tag object, if it conforms to the [`NFCFeliCaTag`](../nfcfelicatag.md) protocol; otherwise, returns `nil`.

## See Also

### Getting the Tag Type

- [`type`](type.md) — The tag type.
- [`asNFCISO15693Tag`](asnfciso15693tag.md) — Returns the tag as an ISO 15693 tag object.
- [`asNFCISO7816Tag`](asnfciso7816tag.md) — Returns the tag as an ISO 7816 tag object.
- [`asNFCMiFareTag`](asnfcmifaretag.md) — Returns the tag as a MIFARE tag object.
- [`NFCTagType`](../nfctagtype.md) — Constants that identify the type of an NFC tag.
