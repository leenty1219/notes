---
title: "init(data:)"
path: /documentation/corenfc/nfciso7816apdu/init(data:)
url: https://developer.apple.com/documentation/corenfc/nfciso7816apdu/init(data:)
kind: init
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# init(data:)

*Initializer*

Creates an APDU object with the data buffer containing the full APDU.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
init?(data: Data)
```

## Parameters

- `data`: A data buffer containing the full APDU.

## Return Value

A newly initialized APDU object.

## See Also

### Creating an APDU Object

- [`init(instructionClass:instructionCode:p1Parameter:p2Parameter:data:expectedResponseLength:)`](init(instructionclass_instructioncode_p1parameter_p2parameter_data_expectedresponselength_)~60f2d4.md) — Creates an APDU object with the instruction class and code, parameter bytes, and expected response length.
