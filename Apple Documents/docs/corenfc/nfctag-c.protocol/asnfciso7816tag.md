---
title: "asNFCISO7816Tag"
path: /documentation/corenfc/nfctag-c.protocol/asnfciso7816tag
url: https://developer.apple.com/documentation/corenfc/nfctag-c.protocol/asnfciso7816tag
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# asNFCISO7816Tag

*Instance Method*

Returns the tag as an ISO 7816 tag object.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```occ
- (id<NFCISO7816Tag>) asNFCISO7816Tag;
```

## Return Value

The tag object, if it conforms to the [`NFCISO7816Tag`](../nfciso7816tag.md) protocol; otherwise, returns `nil`.

## See Also

### Getting the Tag Type

- [`type`](type.md) — The tag type.
- [`asNFCISO15693Tag`](asnfciso15693tag.md) — Returns the tag as an ISO 15693 tag object.
- [`asNFCFeliCaTag`](asnfcfelicatag.md) — Returns the tag as a FeliCa tag object.
- [`asNFCMiFareTag`](asnfcmifaretag.md) — Returns the tag as a MIFARE tag object.
- [`NFCTagType`](../nfctagtype.md) — Constants that identify the type of an NFC tag.
