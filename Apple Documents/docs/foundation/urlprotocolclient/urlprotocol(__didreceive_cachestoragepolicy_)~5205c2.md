---
title: "urlProtocol(_:didReceive:cacheStoragePolicy:)"
path: /documentation/foundation/urlprotocolclient/urlprotocol(_:didreceive:cachestoragepolicy:)
url: https://developer.apple.com/documentation/foundation/urlprotocolclient/urlprotocol(_:didreceive:cachestoragepolicy:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlProtocol(_:didReceive:cacheStoragePolicy:)

*Instance Method*

Tells the client that the protocol implementation has created a response object for the request.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func urlProtocol(_ protocol: URLProtocol, didReceive response: URLResponse, cacheStoragePolicy policy: URLCache.StoragePolicy)
```

## Parameters

- `protocol`: The URL protocol object sending the message.
- `response`: The newly available response object.
- `policy`: The cache storage policy for the response.

## Discussion

The implementation should use the provided cache storage policy to determine whether to store the response in a cache.
