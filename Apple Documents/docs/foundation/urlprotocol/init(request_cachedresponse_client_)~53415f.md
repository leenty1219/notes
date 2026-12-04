---
title: "init(request:cachedResponse:client:)"
path: /documentation/foundation/urlprotocol/init(request:cachedresponse:client:)
url: https://developer.apple.com/documentation/foundation/urlprotocol/init(request:cachedresponse:client:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(request:cachedResponse:client:)

*Initializer*

Creates a URL protocol instance to handle the request.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(request: URLRequest, cachedResponse: CachedURLResponse?, client: (any URLProtocolClient)?)
```

## Parameters

- `request`: The URL request for the URL protocol object. This request is retained.
- `cachedResponse`: A cached response for the request; it may be `nil` if there is no existing cached response for the request.
- `client`: An object that provides an implementation of the [`URLProtocolClient`](../urlprotocolclient.md) protocol that this instance uses to communicate with the URL Loading System. This client object is retained.

## Return Value

The initialized protocol object.

## Discussion

Subclasses should override this method to do any custom initialization. Don’t call this method explicitly. When you register your custom protocol class, the system will initialize instances of your protocol as needed.

This is the designated initializer for [`URLProtocol`](../urlprotocol.md).

## See Also

### Creating protocol objects

- [`init(task:cachedResponse:client:)`](init(task_cachedresponse_client_)~a22d88.md) — Creates a URL protocol instance to handle the task.
