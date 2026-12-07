---
title: "messageReceivedFromContainingApp(withName:userInfo:)"
path: /documentation/safariservices/sfsafariextensionhandling/messagereceivedfromcontainingapp(withname:userinfo:)
url: https://developer.apple.com/documentation/safariservices/sfsafariextensionhandling/messagereceivedfromcontainingapp(withname:userinfo:)
kind: method
module: Safari Services
platforms: "macOS 10.12.4+"
---

# messageReceivedFromContainingApp(withName:userInfo:)

*Instance Method*

A method the system calls when the extension receives a message from the extension’s containing app.

**Availability:** macOS 10.12.4+

```swift
optional func messageReceivedFromContainingApp(withName messageName: String, userInfo: [String : Any]? = nil)
```

## Parameters

- `messageName`: A string that identifies the message.
- `userInfo`: Optional message content.

## See Also

### Related Documentation

- [`dispatchMessage(withName:toExtensionWithIdentifier:userInfo:completionHandler:)`](../sfsafariapplication/dispatchmessage(withname_toextensionwithidentifier_userinfo_completionhandler_)~287591.md) — Sends a message to a Safari app extension, launching Safari if necessary.

### Receiving Messages in Your App Extension

- [`messageReceived(withName:from:userInfo:)`](messagereceived(withname_from_userinfo_)~03ddab.md) — A method the system calls when the extension receives a message from an injected script.
