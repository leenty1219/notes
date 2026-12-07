---
title: "NFCTagResponseUnexpectedLengthErrorKey"
path: /documentation/corenfc/nfctagresponseunexpectedlengtherrorkey
url: https://developer.apple.com/documentation/corenfc/nfctagresponseunexpectedlengtherrorkey
kind: var
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCTagResponseUnexpectedLengthErrorKey

*Global Variable*

A user-information dictionary key that indicates an invalid received response packet length.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
let NFCTagResponseUnexpectedLengthErrorKey: String
```

## Discussion

If an error object’s [`userInfo`](../foundation/nserror/userinfo.md) dictionary contains this key, the received response packet length is invalid.

## See Also

### Errors

- [`NFCReaderError.Code`](nfcreadererror-swift.struct/code.md) — Reader session and tag error codes.
- [`NFCReaderError`](nfcreadererror-swift.struct.md) — An error type that indicates problems with reader sessions or tags.
- [`NFCErrorDomain`](nfcerrordomain.md) — The domain for errors associated with Core NFC APIs.
