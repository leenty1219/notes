---
title: "init(response:data:)"
path: /documentation/foundation/cachedurlresponse/init(response:data:)
url: https://developer.apple.com/documentation/foundation/cachedurlresponse/init(response:data:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(response:data:)

*Initializer*

Creates a cached URL response instance.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(response: URLResponse, data: Data)
```

## Parameters

- `response`: The response to cache.
- `data`: The data to cache.

## Return Value

A cached URL response object, containing the response and data.

## Discussion

The cache storage policy is set to the default, [`URLCache.StoragePolicy.allowed`](../urlcache/storagepolicy/allowed.md), and the user info dictionary is set to `nil`.

## See Also

### Creating a cached URL response

- [`init(response:data:userInfo:storagePolicy:)`](init(response_data_userinfo_storagepolicy_)~a492d5.md) — Creates a cached URL response with a given server response, data, user-info dictionary, and storage policy.
