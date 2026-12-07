---
title: "kCFMessagePortSuccess"
path: /documentation/corefoundation/kcfmessageportsuccess
url: https://developer.apple.com/documentation/corefoundation/kcfmessageportsuccess
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFMessagePortSuccess

*Global Variable*

The message was successfully sent and, if a reply was expected, a reply was received.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCFMessagePortSuccess: Int32 { get }
```

## See Also

### Constants

- [`kCFMessagePortSendTimeout`](kcfmessageportsendtimeout.md) — The message could not be sent before the send timeout.
- [`kCFMessagePortReceiveTimeout`](kcfmessageportreceivetimeout.md) — No reply was received before the receive timeout.
- [`kCFMessagePortIsInvalid`](kcfmessageportisinvalid.md) — The message could not be sent because the message port is invalid.
- [`kCFMessagePortTransportError`](kcfmessageporttransporterror.md) — An error occurred trying to send the message.
- [`kCFMessagePortBecameInvalidError`](kcfmessageportbecameinvaliderror.md) — The message port was invalidated.
