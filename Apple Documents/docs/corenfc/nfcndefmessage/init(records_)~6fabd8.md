---
title: "init(records:)"
path: /documentation/corenfc/nfcndefmessage/init(records:)
url: https://developer.apple.com/documentation/corenfc/nfcndefmessage/init(records:)
kind: init
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# init(records:)

*Initializer*

Creates an NDEF message with the specified records.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
init(records: [NFCNDEFPayload])
```

## Parameters

- `records`: An array of payload objects for the message. To create an empty message, pass in an empty array.

## Return Value

A newly initialized NDEF message object.

## See Also

### Creating an NDEF Message

- [`init(data:)`](init(data_)~bd64cf.md) — Creates an NDEF message from raw data representing the message.
