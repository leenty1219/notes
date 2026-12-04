---
title: "init(response:data:userInfo:storagePolicy:)"
path: /documentation/foundation/cachedurlresponse/init(response:data:userinfo:storagepolicy:)
url: https://developer.apple.com/documentation/foundation/cachedurlresponse/init(response:data:userinfo:storagepolicy:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(response:data:userInfo:storagePolicy:)

*Initializer*

Creates a cached URL response with a given server response, data, user-info dictionary, and storage policy.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(response: URLResponse, data: Data, userInfo: [AnyHashable : Any]? = nil, storagePolicy: URLCache.StoragePolicy)
```

## Parameters

- `response`: The response to cache.
- `data`: The data to cache.
- `userInfo`: An optional dictionary of user information. May be `nil`.
- `storagePolicy`: The storage policy for the cached response.

## Return Value

A cached URL response object, containing the response and data.

## See Also

### Creating a cached URL response

- [`init(response:data:)`](init(response_data_)~55d9c5.md) — Creates a cached URL response instance.
