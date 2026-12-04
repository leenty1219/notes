---
title: "wellKnownTypeTextPayload(string:locale:)"
path: /documentation/corenfc/nfcndefpayload/wellknowntypetextpayload(string:locale:)
url: https://developer.apple.com/documentation/corenfc/nfcndefpayload/wellknowntypetextpayload(string:locale:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# wellKnownTypeTextPayload(string:locale:)

*Type Method*

Creates a payload record with text.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
class func wellKnownTypeTextPayload(string text: String, locale: Locale) -> Self?
```

## Parameters

- `text`: Text to include in the payload.
- `locale`: A locale object. This method saves the IANA language code, specified by the locale, to the payload.

## Return Value

An NDEF payload record.

## See Also

### Creating a Payload Record

- [`wellKnownTypeURIPayload(url:)`](wellknowntypeuripayload(url_)~df1345.md) — Creates a payload record with a URI specified as a URL.
- [`wellKnownTypeURIPayload(string:)`](wellknowntypeuripayload(string_)~9bf6fe.md) — Creates a payload record with a URI specified as a string.
- [`init(format:type:identifier:payload:)`](init(format_type_identifier_payload_)~082045.md) — Creates a payload record with the specified format, type, identifier, and payload data.
- [`init(format:type:identifier:payload:chunkSize:)`](init(format_type_identifier_payload_chunksize_)~3c288f.md) — Creates a payload record with the specified format, type, identifier, payload data, and data chunk size.
- [`wellKnowTypeTextPayload(string:locale:)`](wellknowtypetextpayload(string_locale_)~c71c3a.md) — Creates a payload record with text. *(deprecated)*
