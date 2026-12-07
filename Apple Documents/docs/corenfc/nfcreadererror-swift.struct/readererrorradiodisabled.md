---
title: "readerErrorRadioDisabled"
path: /documentation/corenfc/nfcreadererror-swift.struct/readererrorradiodisabled
url: https://developer.apple.com/documentation/corenfc/nfcreadererror-swift.struct/readererrorradiodisabled
kind: property
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# readerErrorRadioDisabled

*Type Property*

The NFC wireless radio on the device is disabled.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```swift
static var readerErrorRadioDisabled: NFCReaderError.Code { get }
```

## Discussion

This condition happens, for example, when a person enables airplane mode on their device.

## See Also

### Other Errors

- [`readerErrorUnsupportedFeature`](readererrorunsupportedfeature.md) — The reader session does not support this feature.
- [`readerErrorInvalidParameter`](readererrorinvalidparameter.md) — An input parameter is invalid.
- [`readerErrorInvalidParameterLength`](readererrorinvalidparameterlength.md) — The length of an input parameter is invalid.
- [`readerErrorParameterOutOfBound`](readererrorparameteroutofbound.md) — A parameter value is outside of the acceptable boundary.
- [`readerErrorSecurityViolation`](readererrorsecurityviolation.md) — A security violation associated with the reader session has occurred.
