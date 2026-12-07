---
title: "defaultCredential(for:)"
path: /documentation/foundation/urlcredentialstorage/defaultcredential(for:)
url: https://developer.apple.com/documentation/foundation/urlcredentialstorage/defaultcredential(for:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# defaultCredential(for:)

*Instance Method*

Returns the default credential for the specified protection space.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func defaultCredential(for space: URLProtectionSpace) -> URLCredential?
```

## Parameters

- `space`: The URL protection space of interest.

## Return Value

The default credential for `space` or `nil` if no default has been set.

## Discussion

If you override this method, also override [`getDefaultCredential(for:task:completionHandler:)`](getdefaultcredential(for_task_completionhandler_)~a12da9.md).

## See Also

### Getting and setting default credentials

- [`getDefaultCredential(for:task:completionHandler:)`](getdefaultcredential(for_task_completionhandler_)~a12da9.md) — Gets the default credential for the specified protection space, which is being accessed by the given task, and passes it to the provided completion handler.
- [`setDefaultCredential(_:for:)`](setdefaultcredential(__for_)~4700aa.md) — Sets the default credential for a specified protection space.
- [`setDefaultCredential(_:for:task:)`](setdefaultcredential(__for_task_)~577871.md) — Sets the default credential for a given protection space, which is being accessed by the given task.
