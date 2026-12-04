---
title: "VASErrorCode"
path: /documentation/corenfc/vaserrorcode
url: https://developer.apple.com/documentation/corenfc/vaserrorcode
kind: typealias
module: Core NFC
platforms: "iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0)"
---

# VASErrorCode

*Type Alias*

Constants representing APDU status codes for a VAS response.

**Availability:** iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0)

```swift
typealias VASErrorCode = NFCVASResponse.ErrorCode
```

## Topics

### Status Codes

- [`VASErrorCodeSuccess`](nfcvasresponse/errorcode/vaserrorcodesuccess.md) — A constant indicating that the `GET VAS DATA` command was successful. *(deprecated)*
- [`VASErrorCodeUserIntervention`](nfcvasresponse/errorcode/vaserrorcodeuserintervention.md) — A constant indicating that the tag requires user intervention. *(deprecated)*

### Data Codes

- [`VASErrorCodeDataNotActivated`](nfcvasresponse/errorcode/vaserrorcodedatanotactivated.md) — A constant indicating that the data isn’t activated. *(deprecated)*
- [`VASErrorCodeDataNotFound`](nfcvasresponse/errorcode/vaserrorcodedatanotfound.md) — A constant indicating that data wasn’t found. *(deprecated)*
- [`VASErrorCodeIncorrectData`](nfcvasresponse/errorcode/vaserrorcodeincorrectdata.md) — A constant indicating that the data is incorrect. *(deprecated)*

### Error Codes

- [`VASErrorCodeUnsupportedApplicationVersion`](nfcvasresponse/errorcode/vaserrorcodeunsupportedapplicationversion.md) — A constant indicating an unsupported application version. *(deprecated)*
- [`VASErrorCodeWrongLCField`](nfcvasresponse/errorcode/vaserrorcodewronglcfield.md) — A constant indicating that the value in the Length Count field is wrong. *(deprecated)*
- [`VASErrorCodeWrongParameters`](nfcvasresponse/errorcode/vaserrorcodewrongparameters.md) — A constant indicating that VAS command parameters are wrong. *(deprecated)*

## See Also

### Getting the Response Status

- [`status`](nfcvasresponse/status.md) — A response APDU status code.
