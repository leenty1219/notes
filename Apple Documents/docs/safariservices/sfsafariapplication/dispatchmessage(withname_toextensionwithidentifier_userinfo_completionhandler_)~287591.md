---
title: "dispatchMessage(withName:toExtensionWithIdentifier:userInfo:completionHandler:)"
path: /documentation/safariservices/sfsafariapplication/dispatchmessage(withname:toextensionwithidentifier:userinfo:completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfsafariapplication/dispatchmessage(withname:toextensionwithidentifier:userinfo:completionhandler:)
kind: method
module: Safari Services
platforms: "macOS 10.12.4+"
---

# dispatchMessage(withName:toExtensionWithIdentifier:userInfo:completionHandler:)

*Type Method*

Sends a message to a Safari app extension, launching Safari if necessary.

**Availability:** macOS 10.12.4+

```swift
class func dispatchMessage(withName messageName: String, toExtensionWithIdentifier identifier: String, userInfo: [String : Any]? = nil, completionHandler: (@Sendable ((any Error)?) -> Void)? = nil)
```
*Platforms: macOS*

```swift
class func dispatchMessage(withName messageName: String, toExtensionWithIdentifier identifier: String, userInfo: [String : Any]? = nil) async throws
```
*Platforms: macOS*

## Parameters

- `messageName`: A string that identifies the message.
- `identifier`: The bundle identifier for the app extension.
- `userInfo`: Optional message content.
- `completionHandler`: A completion handler called when the task completes.

## Mentioned in

- [Passing messages between Safari app extensions and injected scripts](../passing-messages-between-safari-app-extensions-and-injected-scripts.md)

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> class func dispatchMessage(withName messageName: String, toExtensionWithIdentifier identifier: String, userInfo: [String : Any]? = nil) async throws
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

This method may be called only from the app that contains your Safari app extension. If your extension is disabled, nothing happens. If it is enabled, the message is delivered to your app extension. If necessary, this call ensures that Safari is launched and that your extension is running before delivering the message.

> **Note**
>
>  The message is sent to the user’s default version of Safari. For example, if a user has selected [Safari Technology Preview](https://developer.apple.com/safari/technology-preview/) as the default version on their system, the preview version is launched to receive the message.
