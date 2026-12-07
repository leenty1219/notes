---
title: "NFCTypeNameFormat.unchanged"
path: /documentation/corenfc/nfctypenameformat/unchanged
url: https://developer.apple.com/documentation/corenfc/nfctypenameformat/unchanged
kind: case
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# NFCTypeNameFormat.unchanged

*Case*

A type indicating that the payload is part of a series of records containing chunked data.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
case unchanged
```

## Discussion

The first record in a series of chunked data records indicates the type name format for the series. The remaining records have a type name format of [`NFCTypeNameFormat.unchanged`](unchanged.md).

## See Also

### Content Types

- [`NFCTypeNameFormat.absoluteURI`](absoluteuri.md) — A type indicating that the payload contains a uniform resource identifier.
- [`NFCTypeNameFormat.empty`](empty.md) — A type indicating that the payload contains no data.
- [`NFCTypeNameFormat.media`](media.md) — A type indicating that the payload contains media data as defined by RFC 2046.
- [`NFCTypeNameFormat.nfcExternal`](nfcexternal.md) — A type indicating that the payload contains NFC external type data.
- [`NFCTypeNameFormat.nfcWellKnown`](nfcwellknown.md) — A type indicating that the payload contains well-known NFC record type data.
- [`NFCTypeNameFormat.unknown`](unknown.md) — A type indicating that the payload data type is unknown.
