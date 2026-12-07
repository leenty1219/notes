---
title: "wellKnownTypeURIPayload(url:)"
path: /documentation/corenfc/nfcndefpayload/wellknowntypeuripayload(url:)
url: https://developer.apple.com/documentation/corenfc/nfcndefpayload/wellknowntypeuripayload(url:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# wellKnownTypeURIPayload(url:)

*Type Method*

Creates a payload record with a URI specified as a URL.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
class func wellKnownTypeURIPayload(url: URL) -> Self?
```

## Parameters

- `url`: A URL object.

## Return Value

An NDEF payload record.

## See Also

### Creating a Payload Record

- [`wellKnownTypeURIPayload(string:)`](wellknowntypeuripayload(string_)~9bf6fe.md) — Creates a payload record with a URI specified as a string.
- [`wellKnownTypeTextPayload(string:locale:)`](wellknowntypetextpayload(string_locale_)~2511d6.md) — Creates a payload record with text.
- [`init(format:type:identifier:payload:)`](init(format_type_identifier_payload_)~082045.md) — Creates a payload record with the specified format, type, identifier, and payload data.
- [`init(format:type:identifier:payload:chunkSize:)`](init(format_type_identifier_payload_chunksize_)~3c288f.md) — Creates a payload record with the specified format, type, identifier, payload data, and data chunk size.
- [`wellKnowTypeTextPayload(string:locale:)`](wellknowtypetextpayload(string_locale_)~c71c3a.md) — Creates a payload record with text. *(deprecated)*
