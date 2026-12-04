---
title: "CFMessagePortSendRequest Error Codes"
path: /documentation/corefoundation/1561514-cfmessageportsendrequest-error-c
url: https://developer.apple.com/documentation/corefoundation/1561514-cfmessageportsendrequest-error-c
kind: collectionGroup
module: Core Foundation
---

# CFMessagePortSendRequest Error Codes

*API Collection*

Error codes for `CFMessagePortSendRequest`.

## Topics

### Constants

- [`kCFMessagePortSuccess`](kcfmessageportsuccess.md) — The message was successfully sent and, if a reply was expected, a reply was received.
- [`kCFMessagePortSendTimeout`](kcfmessageportsendtimeout.md) — The message could not be sent before the send timeout.
- [`kCFMessagePortReceiveTimeout`](kcfmessageportreceivetimeout.md) — No reply was received before the receive timeout.
- [`kCFMessagePortIsInvalid`](kcfmessageportisinvalid.md) — The message could not be sent because the message port is invalid.
- [`kCFMessagePortTransportError`](kcfmessageporttransporterror.md) — An error occurred trying to send the message.
- [`kCFMessagePortBecameInvalidError`](kcfmessageportbecameinvaliderror.md) — The message port was invalidated.
