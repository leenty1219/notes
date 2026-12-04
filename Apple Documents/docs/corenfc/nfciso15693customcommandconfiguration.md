---
title: "NFCISO15693CustomCommandConfiguration"
path: /documentation/corenfc/nfciso15693customcommandconfiguration
url: https://developer.apple.com/documentation/corenfc/nfciso15693customcommandconfiguration
kind: class
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# NFCISO15693CustomCommandConfiguration

*Class*

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
class NFCISO15693CustomCommandConfiguration
```

## Overview

Configuration options for the Manufacturer Custom command.

## Topics

### Initializers

- [`init(manufacturerCode:customCommandCode:requestParameters:)`](nfciso15693customcommandconfiguration/init(manufacturercode_customcommandcode_requestparameters_)~d387c0.md)
- [`init(manufacturerCode:customCommandCode:requestParameters:maximumRetries:retryInterval:)`](nfciso15693customcommandconfiguration/init(manufacturercode_customcommandcode_requestparameters_maximumretries_retryinterval_)~3f85d3.md)

### Instance Properties

- [`customCommandCode`](nfciso15693customcommandconfiguration/customcommandcode.md)
- [`manufacturerCode`](nfciso15693customcommandconfiguration/manufacturercode.md)
- [`requestParameters`](nfciso15693customcommandconfiguration/requestparameters.md)

## Relationships

### Inherits From

- [`NFCTagCommandConfiguration`](nfctagcommandconfiguration.md) — A set of parameters you use to define the configuration of an NFC tag command.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
