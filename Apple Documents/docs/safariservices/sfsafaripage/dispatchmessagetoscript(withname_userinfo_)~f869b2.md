---
title: "dispatchMessageToScript(withName:userInfo:)"
path: /documentation/safariservices/sfsafaripage/dispatchmessagetoscript(withname:userinfo:)
url: https://developer.apple.com/documentation/safariservices/sfsafaripage/dispatchmessagetoscript(withname:userinfo:)
kind: method
module: Safari Services
platforms: "macOS 10.12+"
---

# dispatchMessageToScript(withName:userInfo:)

*Instance Method*

Dispatches a message from the app extension to the content script injected in this page.

**Availability:** macOS 10.12+

```swift
func dispatchMessageToScript(withName messageName: String, userInfo: [String : Any]? = nil)
```

## Parameters

- `messageName`: A string that identifies the message.
- `userInfo`: An optional dictionary containing additional message content. If a dictionary is provided, values must conform to the W3C standard for safe passing of structured data, such as Boolean objects, numeric values, strings, and arrays.

## Mentioned in

- [Adjusting settings for contextual menu items](../adjusting-settings-for-contextual-menu-items.md)
- [Passing messages between Safari app extensions and injected scripts](../passing-messages-between-safari-app-extensions-and-injected-scripts.md)
