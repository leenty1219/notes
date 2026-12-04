---
title: "remove(_:for:options:task:)"
path: /documentation/foundation/urlcredentialstorage/remove(_:for:options:task:)
url: https://developer.apple.com/documentation/foundation/urlcredentialstorage/remove(_:for:options:task:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# remove(_:for:options:task:)

*Instance Method*

Removes the specified credential from the credential storage for the specified protection space, on behalf of the given task and using the given options.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func remove(_ credential: URLCredential, for protectionSpace: URLProtectionSpace, options: [String : Any]? = nil, task: URLSessionTask)
```

## Parameters

- `credential`: The credential to remove.
- `protectionSpace`: The protection space from which to remove the credential.
- `options`: A dictionary containing options to consider when removing the credential.

  For possible keys, see [Dictionary key for credential removal options](../dictionary-key-for-credential-removal-options.md). You should use this when trying to delete a credential that has the [`URLCredential.Persistence.synchronizable`](../urlcredential/persistence-swift.enum/synchronizable.md) policy.

  > **Note**
>
>  When credential objects that have a `synchronizable` policy are removed, the credential will be removed on all devices that contain this credential.
- `task`: The task using the protection space that you wish to remove the credential for.

## Discussion

The credential is removed from both persistent and temporary storage.

## See Also

### Adding and removing credentials

- [`remove(_:for:)`](remove(__for_)~22beec.md) — Removes the specified credential from the credential storage for the specified protection space.
- [`remove(_:for:options:)`](remove(__for_options_)~a273b3.md) — Removes the specified credential from the credential storage for the specified protection space using the given options.
- [Dictionary key for credential removal options](../dictionary-key-for-credential-removal-options.md) — Key used by the options dictionary passed in [`remove(_:for:options:)`](remove(__for_options_)~a273b3.md).
- [`set(_:for:)`](set(__for_)~906480.md) — Adds a credential to the credential storage for the specified protection space.
- [`set(_:for:task:)`](set(__for_task_)~fc911d.md) — Adds a credential to the credential storage for the specified protection space, on behalf of the specified task.
