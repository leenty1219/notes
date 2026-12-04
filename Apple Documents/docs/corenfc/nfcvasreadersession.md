---
title: "NFCVASReaderSession"
path: /documentation/corenfc/nfcvasreadersession
url: https://developer.apple.com/documentation/corenfc/nfcvasreadersession
kind: class
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCVASReaderSession

*Class*

A reader session for processing Value Added Service (VAS) tags.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
class NFCVASReaderSession
```

## Overview

> **Note**
>
>  Using NFCVASReaderSession requires an entitlement from Apple. Updates will include information about the entitlement and a link to the entitlement request form.

## Topics

### Creating a VAS Reader Session

- [`init(vasCommandConfigurations:delegate:queue:)`](nfcvasreadersession/init(vascommandconfigurations_delegate_queue_)-23h52~ca746b.md) — Creates a VAS reader session.
- [`NFCVASCommandConfiguration`](nfcvascommandconfiguration.md) — An object providing the configuration for a GET VAS DATA command.
- [`NFCVASReaderSessionDelegate`](nfcvasreadersessiondelegate.md) — A protocol that an object implements to receive callbacks from a VAS reader session.

### Initializers

- [`init(VASCommandConfigurations:delegate:queue:)`](nfcvasreadersession/init(vascommandconfigurations_delegate_queue_)-8qhci~e98818.md)

## Relationships

### Inherits From

- [`NFCReaderSession`](nfcreadersession-swift.class.md) — The abstract base class that represents a reader session for detecting NFC tags.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NFCReaderSessionProtocol`](nfcreadersessionprotocol.md) — A general interface for interacting with a reader session.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Reader sessions

- [`NFCNDEFReaderSession`](nfcndefreadersession.md) — A reader session for detecting NFC Data Exchange Format (NDEF) tags.
- [`NFCTagReaderSession`](nfctagreadersession.md) — A reader session for detecting ISO7816, ISO15693, FeliCa, and MIFARE tags.
- [`NFCPaymentTagReaderSession`](nfcpaymenttagreadersession.md) — A reader session that supports the use of payment tags.
- [`NFCReaderSession`](nfcreadersession-swift.class.md) — The abstract base class that represents a reader session for detecting NFC tags.
- [`NFCReaderSessionProtocol`](nfcreadersessionprotocol.md) — A general interface for interacting with a reader session.
- [`Near Field Communication Tag Reader Session Formats Entitlement`](../bundleresources/entitlements/com.apple.developer.nfc.readersession.formats.md) — The Near Field Communication data formats an app can read.
