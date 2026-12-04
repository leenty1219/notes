---
title: "getFileProviderConnection(completionHandler:)"
path: /documentation/foundation/nsfileproviderservice/getfileproviderconnection(completionhandler:)
url: https://developer.apple.com/documentation/foundation/nsfileproviderservice/getfileproviderconnection(completionhandler:)
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# getFileProviderConnection(completionHandler:)

*Instance Method*

Asynchronously returns the service’s connection object.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
func getFileProviderConnection(completionHandler: @escaping @Sendable (NSXPCConnection?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func fileProviderConnection() async throws -> NSXPCConnection
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `completionHandler`: A block that is called on an anonymous background queue. The system passes this block the following parameters:

  - **`connection`**: An [`NSXPCConnection`](../nsxpcconnection.md) object for the service, or `nil` if an error occurs.
- **`error`**: If an error occurs, this property contains an object that describes the error; otherwise, it is set to `nil`.

## See Also

### Accessing the Service

- [`name`](name.md) — The File Provider service’s name.
