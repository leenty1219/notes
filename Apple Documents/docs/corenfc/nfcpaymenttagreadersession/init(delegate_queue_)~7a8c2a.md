---
title: "init(delegate:queue:)"
path: /documentation/corenfc/nfcpaymenttagreadersession/init(delegate:queue:)
url: https://developer.apple.com/documentation/corenfc/nfcpaymenttagreadersession/init(delegate:queue:)
kind: init
module: Core NFC
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# init(delegate:queue:)

*Initializer*

Creates a new session instance for processing NFC payment tags.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
@nonobjc convenience init(delegate: any NFCTagReaderSessionDelegate, queue: DispatchQueue? = nil)
```

## Parameters

- `delegate`: A delegate that receives callbacks about discovered tags and session life cycle events. The session holds a weak reference to the delegate.
- `queue`: A dispatch queue on which to perform delegate callbacks. The session object retains the provided dispatch queue. If this value is `nil`, the framework creates an internal serial dispatch queue for the session.

## Discussion

Creating a session requires that your app have the [`Near Field Communication Tag Reader Session Formats Entitlement`](../../bundleresources/entitlements/com.apple.developer.nfc.readersession.formats.md) entitlement; if it’s missing, your delegate receives the callback [`tagReaderSession(_:didInvalidateWithError:)`](../nfctagreadersessiondelegate-2joku/tagreadersession(__didinvalidatewitherror_)~19b148.md) with the error [`NFCReaderError.Code.readerErrorSecurityViolation`](../nfcreadererror-swift.struct/code/readererrorsecurityviolation.md). Additionally, the app’s information property list must contain a non-empty usage description string. If it’s absent, the delegate doesn’t receive tag-discovery callbacks.

When the session discovers an ISO 7816-compatible tag, the session performs a `SELECT` command for each application identifier provided in [`ISO7816 application identifiers for NFC Tag Reader Session`](../../bundleresources/entitlements/com.apple.developer.nfc.readersession.iso7816.select-identifiers.md). The `SELECT` command searches for the identifiers in the order in which they appear in the array. The session calls the [`tagReaderSession(_:didDetect:)`](../nfctagreadersessiondelegate-2joku/tagreadersession(__diddetect_)~085e2f.md) delegate method after the first successful `SELECT` command. The [`initialSelectedAID`](../nfciso7816tag/initialselectedaid.md) property of the found tag contains the selected identifier.

## See Also

### Creating a tag reader session

- [`NFCTagReaderSessionDelegate`](../nfctagreadersessiondelegate-2joku.md) — A protocol that an object implements to receive callbacks sent from an NFC tag reader session.
