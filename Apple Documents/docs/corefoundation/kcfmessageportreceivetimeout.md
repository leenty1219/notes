---
title: "kCFMessagePortReceiveTimeout"
path: /documentation/corefoundation/kcfmessageportreceivetimeout
url: https://developer.apple.com/documentation/corefoundation/kcfmessageportreceivetimeout
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFMessagePortReceiveTimeout

*Global Variable*

No reply was received before the receive timeout.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCFMessagePortReceiveTimeout: Int32 { get }
```

## See Also

### Constants

- [`kCFMessagePortSuccess`](kcfmessageportsuccess.md) — The message was successfully sent and, if a reply was expected, a reply was received.
- [`kCFMessagePortSendTimeout`](kcfmessageportsendtimeout.md) — The message could not be sent before the send timeout.
- [`kCFMessagePortIsInvalid`](kcfmessageportisinvalid.md) — The message could not be sent because the message port is invalid.
- [`kCFMessagePortTransportError`](kcfmessageporttransporterror.md) — An error occurred trying to send the message.
- [`kCFMessagePortBecameInvalidError`](kcfmessageportbecameinvaliderror.md) — The message port was invalidated.
