---
title: "setDefaultCredential(_:for:)"
path: /documentation/foundation/urlcredentialstorage/setdefaultcredential(_:for:)
url: https://developer.apple.com/documentation/foundation/urlcredentialstorage/setdefaultcredential(_:for:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setDefaultCredential(_:for:)

*Instance Method*

Sets the default credential for a specified protection space.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setDefaultCredential(_ credential: URLCredential, for space: URLProtectionSpace)
```

## Parameters

- `credential`: The URL credential to set as the default for `space`. If the receiver does not contain `credential` in the specified protection space it will be added.
- `space`: The protection space whose default credential is being set.

## Discussion

If you override this method, also override [`setDefaultCredential(_:for:task:)`](setdefaultcredential(__for_task_)~577871.md).

## See Also

### Getting and setting default credentials

- [`defaultCredential(for:)`](defaultcredential(for_)~4ebe60.md) — Returns the default credential for the specified protection space.
- [`getDefaultCredential(for:task:completionHandler:)`](getdefaultcredential(for_task_completionhandler_)~a12da9.md) — Gets the default credential for the specified protection space, which is being accessed by the given task, and passes it to the provided completion handler.
- [`setDefaultCredential(_:for:task:)`](setdefaultcredential(__for_task_)~577871.md) — Sets the default credential for a given protection space, which is being accessed by the given task.
