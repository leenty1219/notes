---
title: "wellKnownTypeURIPayload(string:)"
path: /documentation/corenfc/nfcndefpayload/wellknowntypeuripayload(string:)
url: https://developer.apple.com/documentation/corenfc/nfcndefpayload/wellknowntypeuripayload(string:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# wellKnownTypeURIPayload(string:)

*Type Method*

Creates a payload record with a URI specified as a string.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
class func wellKnownTypeURIPayload(string uri: String) -> Self?
```

## Parameters

- `uri`: A URL string.

## Return Value

An NDEF payload record.

## Discussion

Use this method to create NDEF URI payload records that you can’t create using a URL object, such as a URI containing special characters not represented by 7-bit ASCII encoding such as ä and ö.

## See Also

### Creating a Payload Record

- [`wellKnownTypeURIPayload(url:)`](wellknowntypeuripayload(url_)~df1345.md) — Creates a payload record with a URI specified as a URL.
- [`wellKnownTypeTextPayload(string:locale:)`](wellknowntypetextpayload(string_locale_)~2511d6.md) — Creates a payload record with text.
- [`init(format:type:identifier:payload:)`](init(format_type_identifier_payload_)~082045.md) — Creates a payload record with the specified format, type, identifier, and payload data.
- [`init(format:type:identifier:payload:chunkSize:)`](init(format_type_identifier_payload_chunksize_)~3c288f.md) — Creates a payload record with the specified format, type, identifier, payload data, and data chunk size.
- [`wellKnowTypeTextPayload(string:locale:)`](wellknowtypetextpayload(string_locale_)~c71c3a.md) — Creates a payload record with text. *(deprecated)*
