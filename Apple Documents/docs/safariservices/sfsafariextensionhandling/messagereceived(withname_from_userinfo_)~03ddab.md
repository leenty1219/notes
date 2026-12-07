---
title: "messageReceived(withName:from:userInfo:)"
path: /documentation/safariservices/sfsafariextensionhandling/messagereceived(withname:from:userinfo:)
url: https://developer.apple.com/documentation/safariservices/sfsafariextensionhandling/messagereceived(withname:from:userinfo:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# messageReceived(withName:from:userInfo:)

*Instance Method*

A method the system calls when the extension receives a message from an injected script.

**Availability:** macOS 10.12+

```swift
optional func messageReceived(withName messageName: String, from page: SFSafariPage, userInfo: [String : Any]? = nil)
```

## Parameters

- `messageName`: A string that identifies the message.
- `page`: The page that sent the message.
- `userInfo`: Optional message content. If specified, the dictionary’s value objects conform to the W3C standard for safe passing of structured data, such as Boolean objects, numeric values, strings, and arrays.

## Mentioned in

- [Passing messages between Safari app extensions and injected scripts](../passing-messages-between-safari-app-extensions-and-injected-scripts.md)

## See Also

### Receiving Messages in Your App Extension

- [`messageReceivedFromContainingApp(withName:userInfo:)`](messagereceivedfromcontainingapp(withname_userinfo_)~ce5f94.md) — A method the system calls when the extension receives a message from the extension’s containing app.
