---
title: "remove(_:for:)"
path: /documentation/foundation/urlcredentialstorage/remove(_:for:)
url: https://developer.apple.com/documentation/foundation/urlcredentialstorage/remove(_:for:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# remove(_:for:)

*Instance Method*

Removes the specified credential from the credential storage for the specified protection space.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func remove(_ credential: URLCredential, for space: URLProtectionSpace)
```

## Parameters

- `credential`: The credential to remove.
- `space`: The protection space from which to remove the credential.

## Discussion

If you override this method, also override [`remove(_:for:options:task:)`](remove(__for_options_task_)~925d66.md).

## See Also

### Adding and removing credentials

- [`remove(_:for:options:)`](remove(__for_options_)~a273b3.md) — Removes the specified credential from the credential storage for the specified protection space using the given options.
- [`remove(_:for:options:task:)`](remove(__for_options_task_)~925d66.md) — Removes the specified credential from the credential storage for the specified protection space, on behalf of the given task and using the given options.
- [Dictionary key for credential removal options](../dictionary-key-for-credential-removal-options.md) — Key used by the options dictionary passed in [`remove(_:for:options:)`](remove(__for_options_)~a273b3.md).
- [`set(_:for:)`](set(__for_)~906480.md) — Adds a credential to the credential storage for the specified protection space.
- [`set(_:for:task:)`](set(__for_task_)~fc911d.md) — Adds a credential to the credential storage for the specified protection space, on behalf of the specified task.
