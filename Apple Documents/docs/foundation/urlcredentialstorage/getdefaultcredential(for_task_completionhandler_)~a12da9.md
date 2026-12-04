---
title: "getDefaultCredential(for:task:completionHandler:)"
path: /documentation/foundation/urlcredentialstorage/getdefaultcredential(for:task:completionhandler:)
url: https://developer.apple.com/documentation/foundation/urlcredentialstorage/getdefaultcredential(for:task:completionhandler:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getDefaultCredential(for:task:completionHandler:)

*Instance Method*

Gets the default credential for the specified protection space, which is being accessed by the given task, and passes it to the provided completion handler.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getDefaultCredential(for space: URLProtectionSpace, task: URLSessionTask, completionHandler: @escaping @Sendable (URLCredential?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func defaultCredential(for space: URLProtectionSpace, task: URLSessionTask) async -> URLCredential?
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `space`: The protection space of interest.
- `task`: The task seeking to use the protection space
- `completionHandler`: A completion handler that receives the default credential as its argument, or `nil` if there is no default credential for this combination of protection space and task.

## See Also

### Getting and setting default credentials

- [`defaultCredential(for:)`](defaultcredential(for_)~4ebe60.md) — Returns the default credential for the specified protection space.
- [`setDefaultCredential(_:for:)`](setdefaultcredential(__for_)~4700aa.md) — Sets the default credential for a specified protection space.
- [`setDefaultCredential(_:for:task:)`](setdefaultcredential(__for_task_)~577871.md) — Sets the default credential for a given protection space, which is being accessed by the given task.
