---
title: "init(configuration:delegate:queue:)"
path: /documentation/corenfc/nfctagreadersession/init(configuration:delegate:queue:)-8g6tm
url: https://developer.apple.com/documentation/corenfc/nfctagreadersession/init(configuration:delegate:queue:)-8g6tm
kind: init
module: Core NFC
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+"
---

# init(configuration:delegate:queue:)

*Initializer*

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+

```swift
init(configuration: NFCTagReaderSessionConfiguration, delegate: any __NFCTagReaderSessionDelegate, queue: dispatch_queue_t)
```

## Parameters

- `configuration`: Reader configuration for the session.  The configuration is applied when `[NFCTagReaderSession beginSession]` or `[NFCTagReaderSession restartPolling]` is called.
- `delegate`: The session will hold a weak ARC reference to this `NFCTagReaderSessionDelegate` object.
- `queue`: A dispatch queue where NFCTagReaderSessionDelegate delegate callbacks will be dispatched to.  A nil value will cause the creation of a serial dispatch queue internally for the session.  The session object will retain the provided dispatch queue.

## Return Value

A new NFCTagReaderSession instance.
