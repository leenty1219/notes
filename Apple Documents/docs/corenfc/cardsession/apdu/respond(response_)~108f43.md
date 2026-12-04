---
title: "respond(response:)"
path: /documentation/corenfc/cardsession/apdu/respond(response:)
url: https://developer.apple.com/documentation/corenfc/cardsession/apdu/respond(response:)
kind: method
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# respond(response:)

*Instance Method*

Respond to the session after receiving and processing an APDU.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
final func respond(response: Data) async throws
```

## Parameters

- `response`: The APDU data to send as a response.

## Discussion

Your client must respond to each APDU it receives. Failing to respond throws an error. If your client disposes an APDU object without responding, the card emulation ends.

> **Warning**
>
>  Only respond to a given APDU once. Calling this method more than once raises [`fatalError(_:file:line:)`](../../../swift/fatalerror(__file_line_)~6660e6.md). The exception to this is if the call throws [`CardSession.Error.transmissionError`](../error/transmissionerror.md). In this case, you can retry the response by calling [`respond(response:)`](respond(response_)~108f43.md) again.
