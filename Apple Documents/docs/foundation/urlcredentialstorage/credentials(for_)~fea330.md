---
title: "credentials(for:)"
path: /documentation/foundation/urlcredentialstorage/credentials(for:)
url: https://developer.apple.com/documentation/foundation/urlcredentialstorage/credentials(for:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# credentials(for:)

*Instance Method*

Returns a dictionary containing the credentials for the specified protection space.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func credentials(for space: URLProtectionSpace) -> [String : URLCredential]?
```

## Parameters

- `space`: The protection space whose credentials you want to retrieve.

## Return Value

A dictionary containing the credentials for the specified protection space. The dictionary’s keys are user name strings, and each value is the corresponding [`URLCredential`](../urlcredential.md).

## Discussion

If you override this method, also override [`getCredentials(for:task:completionHandler:)`](getcredentials(for_task_completionhandler_)~fcd0f6.md).

## See Also

### Retrieving credentials

- [`allCredentials`](allcredentials.md) — The credentials for all available protection spaces.
- [`getCredentials(for:task:completionHandler:)`](getcredentials(for_task_completionhandler_)~fcd0f6.md) — Gets a dictionary containing the credentials for the specified protection space, on behalf of the given task, and passes the dictionary to the provided completion handler.
