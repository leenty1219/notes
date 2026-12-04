---
title: "kCFMessagePortSendTimeout"
path: /documentation/corefoundation/kcfmessageportsendtimeout
url: https://developer.apple.com/documentation/corefoundation/kcfmessageportsendtimeout
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFMessagePortSendTimeout

*Global Variable*

The message could not be sent before the send timeout.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCFMessagePortSendTimeout: Int32 { get }
```

## See Also

### Constants

- [`kCFMessagePortSuccess`](kcfmessageportsuccess.md) — The message was successfully sent and, if a reply was expected, a reply was received.
- [`kCFMessagePortReceiveTimeout`](kcfmessageportreceivetimeout.md) — No reply was received before the receive timeout.
- [`kCFMessagePortIsInvalid`](kcfmessageportisinvalid.md) — The message could not be sent because the message port is invalid.
- [`kCFMessagePortTransportError`](kcfmessageporttransporterror.md) — An error occurred trying to send the message.
- [`kCFMessagePortBecameInvalidError`](kcfmessageportbecameinvaliderror.md) — The message port was invalidated.
