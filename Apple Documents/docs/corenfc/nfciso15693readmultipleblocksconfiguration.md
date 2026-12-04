---
title: "NFCISO15693ReadMultipleBlocksConfiguration"
path: /documentation/corenfc/nfciso15693readmultipleblocksconfiguration
url: https://developer.apple.com/documentation/corenfc/nfciso15693readmultipleblocksconfiguration
kind: class
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# NFCISO15693ReadMultipleBlocksConfiguration

*Class*

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
class NFCISO15693ReadMultipleBlocksConfiguration
```

## Overview

Configuration options for the Read Multiple Blocks command.

## Topics

### Initializers

- [`init(range:chunkSize:)`](nfciso15693readmultipleblocksconfiguration/init(range_chunksize_)~d97934.md)
- [`init(range:chunkSize:maximumRetries:retryInterval:)`](nfciso15693readmultipleblocksconfiguration/init(range_chunksize_maximumretries_retryinterval_)~b83215.md)

### Instance Properties

- [`chunkSize`](nfciso15693readmultipleblocksconfiguration/chunksize.md)
- [`range`](nfciso15693readmultipleblocksconfiguration/range.md)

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
