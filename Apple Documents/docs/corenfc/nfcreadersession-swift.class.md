---
title: "NFCReaderSession"
path: /documentation/corenfc/nfcreadersession-swift.class
url: https://developer.apple.com/documentation/corenfc/nfcreadersession-swift.class
kind: class
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# NFCReaderSession

*Class*

The abstract base class that represents a reader session for detecting NFC tags.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
class NFCReaderSession
```

## Overview

You do not create instances of this class. Instead, you create and use an instance of [`NFCNDEFReaderSession`](nfcndefreadersession.md) or [`NFCTagReaderSession`](nfctagreadersession.md). Only one reader session of any type can be active in the system at a time. The system puts additional sessions in a queue and processes them in FIFO order.

## Topics

### Determining Tag Reading Capability

- [`readingAvailable`](nfcreadersession-swift.class/readingavailable.md) — A Boolean value that determines whether the device supports NFC tag reading.

### Working with a Session

- [`delegate`](nfcreadersession-swift.class/delegate.md) — The delegate of the reader session.
- [`sessionQueue`](nfcreadersession-swift.class/sessionqueue.md) — The queue on which the reader session delegate callbacks and completion block handlers are dispatched.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NFCNDEFReaderSession`](nfcndefreadersession.md) — A reader session for detecting NFC Data Exchange Format (NDEF) tags.
- [`NFCTagReaderSession`](nfctagreadersession.md) — A reader session for detecting ISO7816, ISO15693, FeliCa, and MIFARE tags.
- [`NFCVASReaderSession`](nfcvasreadersession.md) — A reader session for processing Value Added Service (VAS) tags.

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
- [`NFCVASReaderSession`](nfcvasreadersession.md) — A reader session for processing Value Added Service (VAS) tags.
- [`NFCReaderSessionProtocol`](nfcreadersessionprotocol.md) — A general interface for interacting with a reader session.
- [`Near Field Communication Tag Reader Session Formats Entitlement`](../bundleresources/entitlements/com.apple.developer.nfc.readersession.formats.md) — The Near Field Communication data formats an app can read.
