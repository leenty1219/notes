---
title: "NFCVASCommandConfiguration"
path: /documentation/corenfc/nfcvascommandconfiguration
url: https://developer.apple.com/documentation/corenfc/nfcvascommandconfiguration
kind: class
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCVASCommandConfiguration

*Class*

An object providing the configuration for a GET VAS DATA command.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
class NFCVASCommandConfiguration
```

## Topics

### Creating a Command Configuration

- [`init(vasMode:passTypeIdentifier:url:)`](nfcvascommandconfiguration/init(vasmode_passtypeidentifier_url_)-9bh8w~bd131a.md) — Creates a VAS command configuration object.

### Setting Configuration Items

- [`mode`](nfcvascommandconfiguration/mode-swift.property.md) — A VAS protocol mode.
- [`VASMode`](vasmode.md) — Constants that indicate the VAS protocol mode. *(deprecated)*
- [`passTypeIdentifier`](nfcvascommandconfiguration/passtypeidentifier.md) — A type identifier for the Wallet Pass.
- [`url`](nfcvascommandconfiguration/url.md) — A merchant URL.

### Initializers

- [`init(VASMode:passTypeIdentifier:url:)`](nfcvascommandconfiguration/init(vasmode_passtypeidentifier_url_)-1dcy0~ff1850.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Creating a VAS Reader Session

- [`init(vasCommandConfigurations:delegate:queue:)`](nfcvasreadersession/init(vascommandconfigurations_delegate_queue_)-23h52~ca746b.md) — Creates a VAS reader session.
- [`NFCVASReaderSessionDelegate`](nfcvasreadersessiondelegate.md) — A protocol that an object implements to receive callbacks from a VAS reader session.
