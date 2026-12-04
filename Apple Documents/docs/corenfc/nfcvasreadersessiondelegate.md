---
title: "NFCVASReaderSessionDelegate"
path: /documentation/corenfc/nfcvasreadersessiondelegate
url: https://developer.apple.com/documentation/corenfc/nfcvasreadersessiondelegate
kind: protocol
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCVASReaderSessionDelegate

*Protocol*

A protocol that an object implements to receive callbacks from a VAS reader session.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
protocol NFCVASReaderSessionDelegate : NSObjectProtocol
```

## Topics

### Handling Session Activation

- [`readerSessionDidBecomeActive(_:)`](nfcvasreadersessiondelegate/readersessiondidbecomeactive(__)~981ebb.md) — Tells the delegate that the reader session is active.

### Receiving VAS Responses

- [`readerSession(_:didReceive:)`](nfcvasreadersessiondelegate/readersession(__didreceive_)~7649f8.md) — Tells the delegate that the reader session received a VAS response.
- [`NFCVASResponse`](nfcvasresponse.md) — An object representing the response from a single `GET VAS DATA` command.

### Handling an Invalidated Session

- [`readerSession(_:didInvalidateWithError:)`](nfcvasreadersessiondelegate/readersession(__didinvalidatewitherror_)~c1a13f.md) — Tells the delegate that the session become invalid and provides the reason.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Creating a VAS Reader Session

- [`init(vasCommandConfigurations:delegate:queue:)`](nfcvasreadersession/init(vascommandconfigurations_delegate_queue_)-23h52~ca746b.md) — Creates a VAS reader session.
- [`NFCVASCommandConfiguration`](nfcvascommandconfiguration.md) — An object providing the configuration for a GET VAS DATA command.
