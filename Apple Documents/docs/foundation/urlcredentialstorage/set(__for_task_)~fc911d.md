---
title: "set(_:for:task:)"
path: /documentation/foundation/urlcredentialstorage/set(_:for:task:)
url: https://developer.apple.com/documentation/foundation/urlcredentialstorage/set(_:for:task:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# set(_:for:task:)

*Instance Method*

Adds a credential to the credential storage for the specified protection space, on behalf of the specified task.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func set(_ credential: URLCredential, for protectionSpace: URLProtectionSpace, task: URLSessionTask)
```

## Parameters

- `credential`: The credential to add. If a credential with the same user name already exists in `space`, then `credential` replaces the existing object.
- `protectionSpace`: The protection space to which to add the credential.
- `task`: The task accessing the specified protection space. Subclasses of [`URLCredentialStorage`](../urlcredentialstorage.md) may use the request URL or other properties of this task to affect how the default credential is stored.

## See Also

### Adding and removing credentials

- [`remove(_:for:)`](remove(__for_)~22beec.md) — Removes the specified credential from the credential storage for the specified protection space.
- [`remove(_:for:options:)`](remove(__for_options_)~a273b3.md) — Removes the specified credential from the credential storage for the specified protection space using the given options.
- [`remove(_:for:options:task:)`](remove(__for_options_task_)~925d66.md) — Removes the specified credential from the credential storage for the specified protection space, on behalf of the given task and using the given options.
- [Dictionary key for credential removal options](../dictionary-key-for-credential-removal-options.md) — Key used by the options dictionary passed in [`remove(_:for:options:)`](remove(__for_options_)~a273b3.md).
- [`set(_:for:)`](set(__for_)~906480.md) — Adds a credential to the credential storage for the specified protection space.
