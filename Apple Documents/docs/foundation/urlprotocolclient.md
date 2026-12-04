---
title: "URLProtocolClient"
path: /documentation/foundation/urlprotocolclient
url: https://developer.apple.com/documentation/foundation/urlprotocolclient
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLProtocolClient

*Protocol*

The interface used by [`URLProtocol`](urlprotocol.md) subclasses to communicate with the URL Loading System.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol URLProtocolClient : NSObjectProtocol, Sendable
```

## Overview

Don’t implement this protocol in your application. Instead, your [`URLProtocol`](urlprotocol.md) subclass calls methods of this protocol on its own [`client`](urlprotocol/client.md) property.

## Topics

### Creating a response

- [`urlProtocol(_:didReceive:cacheStoragePolicy:)`](urlprotocolclient/urlprotocol(__didreceive_cachestoragepolicy_)~5205c2.md) — Tells the client that the protocol implementation has created a response object for the request.

### Handling redirects

- [`urlProtocol(_:wasRedirectedTo:redirectResponse:)`](urlprotocolclient/urlprotocol(__wasredirectedto_redirectresponse_)~a68c20.md) — Tells the client that the protocol implementation has been redirected.

### Working with cache data

- [`urlProtocol(_:cachedResponseIsValid:)`](urlprotocolclient/urlprotocol(__cachedresponseisvalid_)~50f9cd.md) — Tells the client that a cached response is valid.

### Handling authentication challenges

- [`urlProtocol(_:didCancel:)`](urlprotocolclient/urlprotocol(__didcancel_)~e04182.md) — Tells the client that an authentication challenge has been canceled.
- [`urlProtocol(_:didReceive:)`](urlprotocolclient/urlprotocol(__didreceive_)~6dab3b.md) — Tells the client that the URL Loading System received an authentication challenge.

### Indicating loading progress or failure

- [`urlProtocol(_:didFailWithError:)`](urlprotocolclient/urlprotocol(__didfailwitherror_)~62cd45.md) — Tells the client that the load request failed due to an error.
- [`urlProtocol(_:didLoad:)`](urlprotocolclient/urlprotocol(__didload_)~07b6f7.md) — Tells the client that the protocol implementation has loaded some data.
- [`urlProtocolDidFinishLoading(_:)`](urlprotocolclient/urlprotocoldidfinishloading(__)~10a8b2.md) — Tells the client that the protocol implementation has finished loading.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting protocol attributes

- [`cachedResponse`](urlprotocol/cachedresponse.md) — The protocol’s cached response.
- [`client`](urlprotocol/client.md) — The object the protocol uses to communicate with the URL loading system.
- [`request`](urlprotocol/request.md) — The protocol’s request.
- [`task`](urlprotocol/task.md) — The protocol’s task.
