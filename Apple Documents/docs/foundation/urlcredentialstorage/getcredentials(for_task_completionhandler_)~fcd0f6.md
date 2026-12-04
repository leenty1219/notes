---
title: "getCredentials(for:task:completionHandler:)"
path: /documentation/foundation/urlcredentialstorage/getcredentials(for:task:completionhandler:)
url: https://developer.apple.com/documentation/foundation/urlcredentialstorage/getcredentials(for:task:completionhandler:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getCredentials(for:task:completionHandler:)

*Instance Method*

Gets a dictionary containing the credentials for the specified protection space, on behalf of the given task, and passes the dictionary to the provided completion handler.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getCredentials(for protectionSpace: URLProtectionSpace, task: URLSessionTask, completionHandler: @escaping @Sendable ([String : URLCredential]?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func credentials(for protectionSpace: URLProtectionSpace, task: URLSessionTask) async -> [String : URLCredential]?
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `protectionSpace`: The protection space whose credentials you want to retrieve.
- `task`: The task accessing the specified protection space.
- `completionHandler`: A completion handler that receives a single argument with the credentials for the specified protection space and task. The dictionary’s keys are user name strings, and the corresponding value is a [`URLCredential`](../urlcredential.md). If no credential has been set for this space, the argument to the completion handler is `nil`.

## See Also

### Retrieving credentials

- [`allCredentials`](allcredentials.md) — The credentials for all available protection spaces.
- [`credentials(for:)`](credentials(for_)~fea330.md) — Returns a dictionary containing the credentials for the specified protection space.
