---
title: "allCredentials"
path: /documentation/foundation/urlcredentialstorage/allcredentials
url: https://developer.apple.com/documentation/foundation/urlcredentialstorage/allcredentials
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# allCredentials

*Instance Property*

The credentials for all available protection spaces.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var allCredentials: [URLProtectionSpace : [String : URLCredential]] { get }
```

## Discussion

The dictionary has keys corresponding to the [`URLProtectionSpace`](../urlprotectionspace.md) instances. The values are dictionaries where the keys are user name strings, and each value is the corresponding [`URLCredential`](../urlcredential.md) instances.

## See Also

### Retrieving credentials

- [`credentials(for:)`](credentials(for_)~fea330.md) — Returns a dictionary containing the credentials for the specified protection space.
- [`getCredentials(for:task:completionHandler:)`](getcredentials(for_task_completionhandler_)~fcd0f6.md) — Gets a dictionary containing the credentials for the specified protection space, on behalf of the given task, and passes the dictionary to the provided completion handler.
