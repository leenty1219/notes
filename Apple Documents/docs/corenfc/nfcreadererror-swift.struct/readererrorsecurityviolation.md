---
title: "readerErrorSecurityViolation"
path: /documentation/corenfc/nfcreadererror-swift.struct/readererrorsecurityviolation
url: https://developer.apple.com/documentation/corenfc/nfcreadererror-swift.struct/readererrorsecurityviolation
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# readerErrorSecurityViolation

*Type Property*

A security violation associated with the reader session has occurred.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
static var readerErrorSecurityViolation: NFCReaderError.Code { get }
```

## See Also

### Other Errors

- [`readerErrorUnsupportedFeature`](readererrorunsupportedfeature.md) — The reader session does not support this feature.
- [`readerErrorInvalidParameter`](readererrorinvalidparameter.md) — An input parameter is invalid.
- [`readerErrorInvalidParameterLength`](readererrorinvalidparameterlength.md) — The length of an input parameter is invalid.
- [`readerErrorParameterOutOfBound`](readererrorparameteroutofbound.md) — A parameter value is outside of the acceptable boundary.
- [`readerErrorRadioDisabled`](readererrorradiodisabled.md) — The NFC wireless radio on the device is disabled.
