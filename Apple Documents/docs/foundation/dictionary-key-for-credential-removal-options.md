---
title: "Dictionary key for credential removal options"
path: /documentation/foundation/dictionary-key-for-credential-removal-options
url: https://developer.apple.com/documentation/foundation/dictionary-key-for-credential-removal-options
kind: collectionGroup
module: Foundation
---

# Dictionary key for credential removal options

*API Collection*

Key used by the options dictionary passed in [`remove(_:for:options:)`](urlcredentialstorage/remove(__for_options_)~a273b3.md).

## Topics

### Options

- [`NSURLCredentialStorageRemoveSynchronizableCredentials`](nsurlcredentialstorageremovesynchronizablecredentials.md) — The corresponding value is an `NSNumber` object representing a Boolean value that indicates whether credentials which contain the [`URLCredential.Persistence.synchronizable`](urlcredential/persistence-swift.enum/synchronizable.md) attrib...

## See Also

### Adding and removing credentials

- [`remove(_:for:)`](urlcredentialstorage/remove(__for_)~22beec.md) — Removes the specified credential from the credential storage for the specified protection space.
- [`remove(_:for:options:)`](urlcredentialstorage/remove(__for_options_)~a273b3.md) — Removes the specified credential from the credential storage for the specified protection space using the given options.
- [`remove(_:for:options:task:)`](urlcredentialstorage/remove(__for_options_task_)~925d66.md) — Removes the specified credential from the credential storage for the specified protection space, on behalf of the given task and using the given options.
- [`set(_:for:)`](urlcredentialstorage/set(__for_)~906480.md) — Adds a credential to the credential storage for the specified protection space.
- [`set(_:for:task:)`](urlcredentialstorage/set(__for_task_)~fc911d.md) — Adds a credential to the credential storage for the specified protection space, on behalf of the specified task.
