---
title: "init(format:type:identifier:payload:chunkSize:)"
path: /documentation/corenfc/nfcndefpayload/init(format:type:identifier:payload:chunksize:)
url: https://developer.apple.com/documentation/corenfc/nfcndefpayload/init(format:type:identifier:payload:chunksize:)
kind: init
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# init(format:type:identifier:payload:chunkSize:)

*Initializer*

Creates a payload record with the specified format, type, identifier, payload data, and data chunk size.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
init(format: NFCTypeNameFormat, type: Data, identifier: Data, payload: Data, chunkSize: Int)
```

## Parameters

- `format`: A NFC type name format value.
- `type`: A data object describing the type of payload. If the data is empty, the method excludes this field from the payload record.
- `identifier`: A URI reference that identifies the payload. If the data is empty, the method excludes this field from the payload record.
- `payload`: A data object containing the payload data. If the data is empty, the method excludes this field from the payload record.
- `chunkSize`: The maximum size of a payload chunk. A value of zero indicates that the payload fits in a single record, that is, no chunking of the payload.

## Return Value

A newly initialized payload record object.

## See Also

### Creating a Payload Record

- [`wellKnownTypeURIPayload(url:)`](wellknowntypeuripayload(url_)~df1345.md) — Creates a payload record with a URI specified as a URL.
- [`wellKnownTypeURIPayload(string:)`](wellknowntypeuripayload(string_)~9bf6fe.md) — Creates a payload record with a URI specified as a string.
- [`wellKnownTypeTextPayload(string:locale:)`](wellknowntypetextpayload(string_locale_)~2511d6.md) — Creates a payload record with text.
- [`init(format:type:identifier:payload:)`](init(format_type_identifier_payload_)~082045.md) — Creates a payload record with the specified format, type, identifier, and payload data.
- [`wellKnowTypeTextPayload(string:locale:)`](wellknowtypetextpayload(string_locale_)~c71c3a.md) — Creates a payload record with text. *(deprecated)*
