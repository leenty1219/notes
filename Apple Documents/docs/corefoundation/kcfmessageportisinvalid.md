---
title: "kCFMessagePortIsInvalid"
path: /documentation/corefoundation/kcfmessageportisinvalid
url: https://developer.apple.com/documentation/corefoundation/kcfmessageportisinvalid
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFMessagePortIsInvalid

*Global Variable*

The message could not be sent because the message port is invalid.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCFMessagePortIsInvalid: Int32 { get }
```

## See Also

### Constants

- [`kCFMessagePortSuccess`](kcfmessageportsuccess.md) — The message was successfully sent and, if a reply was expected, a reply was received.
- [`kCFMessagePortSendTimeout`](kcfmessageportsendtimeout.md) — The message could not be sent before the send timeout.
- [`kCFMessagePortReceiveTimeout`](kcfmessageportreceivetimeout.md) — No reply was received before the receive timeout.
- [`kCFMessagePortTransportError`](kcfmessageporttransporterror.md) — An error occurred trying to send the message.
- [`kCFMessagePortBecameInvalidError`](kcfmessageportbecameinvaliderror.md) — The message port was invalidated.
