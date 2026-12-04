---
title: "kCFMessagePortTransportError"
path: /documentation/corefoundation/kcfmessageporttransporterror
url: https://developer.apple.com/documentation/corefoundation/kcfmessageporttransporterror
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFMessagePortTransportError

*Global Variable*

An error occurred trying to send the message.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCFMessagePortTransportError: Int32 { get }
```

## See Also

### Constants

- [`kCFMessagePortSuccess`](kcfmessageportsuccess.md) — The message was successfully sent and, if a reply was expected, a reply was received.
- [`kCFMessagePortSendTimeout`](kcfmessageportsendtimeout.md) — The message could not be sent before the send timeout.
- [`kCFMessagePortReceiveTimeout`](kcfmessageportreceivetimeout.md) — No reply was received before the receive timeout.
- [`kCFMessagePortIsInvalid`](kcfmessageportisinvalid.md) — The message could not be sent because the message port is invalid.
- [`kCFMessagePortBecameInvalidError`](kcfmessageportbecameinvaliderror.md) — The message port was invalidated.
